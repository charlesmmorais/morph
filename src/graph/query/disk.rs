//! Execute connected patterns over verified MORPH013 pages.
use super::*;
use crate::{graph::{Attributes,Direction,storage::{Receipt,Store}},identity::Id};
use sha2::{Digest,Sha256};
use std::{fs::{File,OpenOptions},io::{Read,Write},path::Path,
    sync::{Mutex,atomic::{AtomicUsize,Ordering::Relaxed}},thread};

pub struct DiskSession {
    stores:Vec<Store>,
    mlid:Id,
    indexes:BTreeMap<String,Vec<u8>>,
}

#[derive(Debug)]
pub struct DiskReport {
    pub output:Output,
    pub page_reads:u64,
    pub page_hits:u64,
    pub bytes_read:u64,
    pub cache_pages:Vec<usize>,
    pub workers:usize,
}

const HEADER:&[u8;8]=b"MORPHIX1";
const MAX_INDEX:u64=40_065_577;

fn digest(v:&Value)->Option<Id> {
    if !v.is_string() && !v.is_boolean() && !v.is_i64() {return None;}
    Some(Sha256::digest(v.to_string().as_bytes()).into())
}

fn lookup(data:&[u8],key:Id)->Vec<u64> {
    let mut lo=0;
    let mut hi=data.len()/40;
    while lo<hi {
        let mid=(lo+hi)/2;
        if data[40*mid..40*mid+32]<key[..] {lo=mid+1;} else {hi=mid;}
    }
    data[40*lo..].chunks_exact(40).take_while(|r|r[..32]==key)
        .map(|r|u64::from_be_bytes(r[32..].try_into().unwrap())).collect()
}

struct Seeds {
    ids:Option<Vec<u64>>,
    method:String,
}

impl Seeds {
    fn len(&self,store:&Store)->usize {
        self.ids.as_ref().map_or(store.counts().0 as usize,Vec::len)
    }

    fn id(&self,store:&mut Store,i:usize)->Result<u64> {
        match &self.ids {Some(ids)=>Ok(ids[i]),None=>store.vertex_id(i as u32)}
    }

    fn estimate(&self,store:&mut Store,incoming:bool)->Result<u64> {
        let n=self.len(store);
        let sample=n.min(8);
        if sample==0 {return Ok(0);}
        let mut sum=0;
        for i in 0..sample {
            let id=self.id(store,i*n/sample)?;
            sum+=store.page_cost(id,incoming)?;
        }
        Ok((sum*n as u64).div_ceil(sample as u64))
    }
}

impl DiskSession {
    /// A worker owns its file cursor and verified cache. No shared seek state.
    pub fn open(path:impl AsRef<Path>,receipt:Receipt,workers:usize)->Result<Self> {
        if !(1..=8).contains(&workers) {return Err(error("expected 1..8 workers"));}
        let mut stores=Vec::new();
        for _ in 0..workers {
            let mut s=Store::open(path.as_ref(),receipt,64)?;
            s.adaptive(1024);
            stores.push(s);
        }
        Ok(Self{stores,mlid:receipt.mlid,indexes:BTreeMap::new()})
    }

    /// Create a separate, immutable vertex equality index. Keep its digest trusted.
    pub fn build_index(&mut self,name:&str,path:impl AsRef<Path>)->Result<Id> {
        if name.is_empty() || name.len()>65535 {return Err(error("invalid property name"));}
        let store=&mut self.stores[0];
        let key=name.to_owned();
        let mut entries=Vec::new();
        for i in 0..store.counts().0 {
            let id=store.vertex_id(i)?;
            let v=store.vertex(id)?.ok_or_else(||error("missing vertex"))?;
            if let Some(hash)=digest(&property(&v.attrs,&key)) {
                let mut record=[0;40];
                record[..32].copy_from_slice(&hash);
                record[32..].copy_from_slice(&id.to_be_bytes());
                entries.push(record);
            }
        }
        entries.sort_unstable();
        let mut file=io::BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);
        let mut h=Sha256::new();
        let mut put=|b:&[u8]|->Result<()> {file.write_all(b)?;h.update(b);Ok(())};
        put(HEADER)?;
        put(&self.mlid)?;
        put(&(name.len() as u16).to_le_bytes())?;
        put(name.as_bytes())?;
        for e in entries {put(&e)?;}
        file.flush()?;
        file.get_ref().sync_all()?;
        Ok(h.finalize().into())
    }

    pub fn attach_index(&mut self,path:impl AsRef<Path>,expected:Id)->Result<()> {
        let mut bytes=vec![];
        File::open(path)?.take(MAX_INDEX+1).read_to_end(&mut bytes)?;
        if bytes.len()<43 || bytes.len() as u64>MAX_INDEX || Sha256::digest(&bytes)[..]!=expected
            || &bytes[..8]!=HEADER || bytes[8..40]!=self.mlid {
            return Err(error("invalid index digest or graph identity"));
        }
        let n=u16::from_le_bytes([bytes[40],bytes[41]]) as usize;
        if n==0 || bytes.len()<42+n {return Err(error("invalid index header"));}
        let name=std::str::from_utf8(&bytes[42..42+n]).map_err(|_|error("invalid key"))?.to_owned();
        if self.indexes.len()>=4 && !self.indexes.contains_key(&name) {return Err(error("index limit"));}
        bytes.drain(..42+n);
        let rows=bytes.chunks_exact(40);
        if bytes.len()%40!=0 || rows.len()>self.stores[0].counts().0 as usize ||
            rows.clone().zip(rows.skip(1)).any(|(a,b)|a>=b) {return Err(error("invalid postings"));}
        self.indexes.insert(name,bytes);
        Ok(())
    }

    fn seeds(&self,q:&Query,slot:usize)->Seeds {
        let mut best=Seeds{ids:None,method:"scan".into()};
        for Test(e,op,v) in &q.tests {
            if op!="=" {continue;}
            match e {
                Expr::Id(i) if *i==slot && v.is_u64()=>
                    return Seeds{ids:Some(vec![v.as_u64().unwrap()]),method:"ID".into()},
                Expr::Property(i,key) if *i==slot=>{
                    if let (Some(index),Some(hash))=(self.indexes.get(key),digest(v)) {
                        let ids=lookup(index,hash);
                        if best.ids.as_ref().is_none_or(|old|ids.len()<old.len()) {
                            best=Seeds{ids:Some(ids),method:format!("index {key}")};
                        }
                    }
                }
                _=>()
            }
        }
        best
    }

    pub fn query(&mut self,text:&str)->Result<DiskReport> {
        let q=parse::parse(text)?;
        if q.columns.iter().map(|c|&c.expr).chain(q.tests.iter().map(|t|&t.0))
            .any(|e|matches!(e,Expr::PageRank(_)|Expr::Louvain(_))) {
            return Err(error("whole-graph scores require the memory reader"));
        }
        let before:Vec<_>=self.stores.iter().map(Store::stats).collect();
        let n=q.incoming.len();
        let left=self.seeds(&q,0);
        let right=self.seeds(&q,2*n);
        let store=&mut self.stores[0];
        let reversible=n>0 && q.sources.iter().enumerate().all(|(i,&s)|s==2*i);
        let (reverse,cost)=if reversible {
            let a=left.estimate(store,q.incoming[0])?;
            let b=right.estimate(store,!q.incoming[n-1])?;
            (b<a,format!(" estimated={a}/{b}"))
        } else {(false,String::new())};
        let seeds=if reverse {right} else {left};
        let jobs=if n==0 {seeds.len(store)} else {store.segments()};
        let workers=self.stores.len().min(jobs.max(1));
        let plan=format!("MORPH013 {} {}{} workers={workers}",
            if reverse {"backward"} else {"forward"},seeds.method,cost);
        let run=Execution{q:&q,reverse,seeds:&seeds,workers,
            inspected:AtomicUsize::new(0),rows:Mutex::new(Results::default())};
        if workers==1 {
            run.execute(&mut self.stores[0],0)?;
        } else {
            thread::scope(|scope|->Result<()> {
                let mut tasks=vec![];
                let exec=&run;
                for (i,s) in self.stores[..workers].iter_mut().enumerate() {
                    tasks.push(thread::Builder::new().spawn_scoped(scope,move ||exec.execute(s,i))?);
                }
                for task in tasks {task.join().map_err(|_|error("worker failure"))??;}
                Ok(())
            })?;
        }
        let mut rows=run.rows.into_inner().map_err(|_|error("worker failure"))?;
        rows.inspected=run.inspected.into_inner();
        let mut report=DiskReport{output:rows.finish(q,plan)?,workers,page_reads:0,page_hits:0,
            bytes_read:0,cache_pages:Vec::new()};
        for (s,b) in self.stores.iter().zip(before) {
            report.page_reads+=s.stats().misses-b.misses;
            report.page_hits+=s.stats().hits-b.hits;
            report.bytes_read+=s.stats().bytes-b.bytes;
            report.cache_pages.push(s.capacity());
        }
        Ok(report)
    }
}

struct Execution<'a> {
    q:&'a Query,reverse:bool,seeds:&'a Seeds,workers:usize,
    inspected:AtomicUsize,rows:Mutex<Results>,
}

type Item=(u64,Attributes);
fn scalar(expr:&Expr,item:&Item)->Value {
    match expr {
        Expr::Id(_)=>item.0.into(),
        Expr::Label(_)=>item.1.label.clone().into(),
        Expr::Property(_,name)=>property(&item.1,name),
        _=>unreachable!(),
    }
}

impl Execution<'_> {
    fn accepts(&self,slot:usize,item:&Item)->bool {
        if self.q.labels[slot].as_ref().is_some_and(|s|s!=&item.1.label) {return false;}
        self.q.tests.iter().all(|Test(e,op,v)|match e {
            Expr::Id(i)|Expr::Property(i,_)|Expr::Label(i) if *i==slot=>compare(&scalar(e,item),op,v),
            _=>true,
        })
    }

    fn execute(&self,s:&mut Store,worker:usize)->Result<()> {
        let n=self.q.incoming.len();
        let (start,stride)=if n==0 {(worker,self.workers)} else {(0,1)};
        for i in (start..self.seeds.len(s)).step_by(stride) {
            let id=self.seeds.id(s,i)?;
            let Some(v)=s.vertex(id)? else {continue};
            let mut path=vec![(id,v.attrs)];
            if !self.accepts(if self.reverse {2*n} else {0},&path[0]) {continue;}
            for depth in self.q.depth.clone().unwrap_or(n..=n) {
                if self.q.tests.iter().any(|Test(e,op,val)|matches!(e,Expr::Length)
                    && !compare(&Value::from(depth),op,val)) {continue;}
                self.walk(s,worker,&mut path,depth)?;
            }
        }
        Ok(())
    }

    fn walk(&self,s:&mut Store,worker:usize,path:&mut Vec<Item>,depth:usize)->Result<()> {
        let step=path.len()/2;
        let var=self.q.depth.is_some();
        if step==depth {
            if self.reverse {path.reverse();}
            let values=self.q.columns.iter().map(|c|match &c.expr {
                Expr::Path=>Value::Array(path.iter().step_by(2).map(|x|x.0.into()).collect()),
                Expr::Edges=>Value::Array(path.iter().skip(1).step_by(2).map(|x|x.0.into()).collect()),
                Expr::Star=>true.into(),Expr::Length=>depth.into(),
                e @ (Expr::Id(i)|Expr::Label(i)|Expr::Property(i,_))=>
                    scalar(e,&path[if var && *i==2 {2*depth} else {*i}]),
                _=>unreachable!(),
            }).collect();
            self.rows.lock().map_err(|_|error("worker failure"))?
                .push(self.q,values,||path.iter().map(|p|p.0).collect())?;
            if self.reverse {path.reverse();}
            return Ok(());
        }
        let k=if var {0} else if self.reverse {depth-1-step} else {step};
        let source=if self.reverse || var {2*step} else {self.q.sources[k]};
        let incoming=self.q.incoming[k]^self.reverse;
        let direction=if incoming {Direction::In} else {Direction::Out};
        let part=if step==0 {(worker,self.workers)} else {(0,1)};
        s.visit_part(path[source].0,direction,part,|store,e|{
            if self.inspected.fetch_add(1,Relaxed)>=5_000_000 {return Err(error("edge inspection budget exceeded"));}
            if path.iter().skip(1).step_by(2).any(|p|p.0==e.id) {return Ok(true);}
            let edge=(e.id,e.attrs);
            if !self.accepts(2*k+1,&edge) {return Ok(true);}
            let id=if incoming {e.src} else {e.dst};
            let v=store.vertex(id)?.ok_or_else(||error("missing endpoint"))?;
            let node=(id,v.attrs);
            let slot=if self.reverse {2*k} else {2*k+2};
            if (!var || step+1==depth) && !self.accepts(slot,&node) {return Ok(true);}
            path.push(edge);
            path.push(node);
            self.walk(store,worker,path,depth)?;
            path.truncate(2*step+1);
            Ok(true)
        })?;
        Ok(())
    }
}
