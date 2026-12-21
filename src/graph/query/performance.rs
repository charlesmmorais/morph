//! Reusable equality postings and a bounded parallel executor.
use super::*;
use std::sync::{Mutex,atomic::{AtomicUsize,Ordering::Relaxed}};
use std::thread;

#[derive(Ord,PartialOrd,Eq,PartialEq)]
enum Key { Number(i64), Text(String), Bool(bool) }

type Index=BTreeMap<Key,Vec<usize>>;

/// All indexes borrow the same immutable reader. No invalidation is required.
pub struct Session<'a> {
    reader:&'a Reader,
    indexes:BTreeMap<String,Index>,
    threads:usize,
    budget:usize,
}

struct Seeds<'a> {
    ids:Option<&'a [usize]>,
    id:Option<u64>,
    key:Option<&'a str>,
}

impl Seeds<'_> {
    fn positions(&self,g:&Graph) -> Vec<usize> {
        if let Some(id)=self.id {return g.position(id).into_iter().collect();}
        if let Some(ids)=self.ids {return ids.to_vec();}
        (0..g.vertices.len()).collect()
    }
    fn count(&self,n:usize)->usize {
        if self.id.is_some() {1} else {self.ids.map_or(n,|v|v.len())}
    }
}

impl<'a> Session<'a> {
    pub fn new(reader:&'a Reader)->Self {
        Self {reader,indexes:BTreeMap::new(),threads:1,budget:5_000_000}
    }

    pub fn workers(&mut self,n:usize)->Result<()> {
        if !(1..=16).contains(&n) {return Err(error("expected 1..16 workers"));}
        self.threads=n;
        Ok(())
    }

    pub fn inspection_budget(&mut self,n:usize)->Result<()> {
        if n>10_000_000 {return Err(error("inspection budget exceeds 10000000"));}
        self.budget=n;
        Ok(())
    }

    /// Index scalar vertex values only. Other comparisons keep the scan path.
    pub fn index_vertex(&mut self,name:&str)->Result<()> {
        if self.indexes.contains_key(name) {return Ok(());}
        if name.is_empty() || name.len()>65535 || self.indexes.len()>=16 {
            return Err(error("invalid property name or index limit reached"));
        }
        let mut index=Index::new();
        for (i,v) in self.reader.graph.vertices.iter().enumerate() {
            let props=&v.attrs.properties;
            let Ok(j)=props.binary_search_by(|(k,_)|k.as_str().cmp(name)) else {continue};
            let key=match &props[j].1 {
                Property::Integer(x)=>Key::Number(*x),
                Property::Text(s)=>Key::Text(s.clone()),
                Property::Bool(b)=>Key::Bool(*b),
                _=>continue,
            };
            index.entry(key).or_default().push(i);
        }
        self.indexes.insert(name.into(),index);
        Ok(())
    }

    fn seeds<'b>(&'b self,q:&'b Query,slot:usize)->Seeds<'b> {
        let mut best=Seeds {id:None,ids:None,key:None};
        for Test(e,op,v) in &q.tests {
            if op!="=" {continue;}
            match e {
                Expr::Id(i) if *i==slot && v.is_u64()=> {
                    best.id=v.as_u64();
                    break;
                }
                Expr::Property(i,name) if *i==slot=>{
                    let Some(index)=self.indexes.get(name) else {continue};
                    let key=match v {
                        Value::Number(n) if n.is_i64()=>Key::Number(n.as_i64().unwrap()),
                        Value::String(s)=>Key::Text(s.clone()),
                        Value::Bool(b)=>Key::Bool(*b),
                        _=>continue,
                    };
                    let ids=index.get(&key).map(Vec::as_slice).unwrap_or_default();
                    if best.ids.is_none_or(|prev| ids.len()<prev.len()) {
                        best.ids=Some(ids);
                        best.key=Some(name);
                    }
                }
                _=>(),
            }
        }
        best
    }

    pub fn query(&self,text:&str)->Result<Output> {
        let q=parse::parse(text)?;
        let n=q.incoming.len();
        let g=&self.reader.graph;
        let (left,right)=(self.seeds(&q,0),self.seeds(&q,2*n));
        let stored_in=self.reader.layout==Layout::Csc;
        let aligned=q.incoming.iter().filter(|&&d| d==stored_in).count();
        let branched=q.sources.iter().enumerate().any(|(i,&s)|s!=2*i);
        let prefer_reverse=self.reader.layout!=Layout::EdgeList && 2*aligned<n;
        // Estimate candidates, adjacency visits and missing index construction.
        let cost=|seed:&Seeds<'_>,rev:bool| {
            let v=g.vertices.len() as u64;
            let e=g.edges.len() as u64;
            let count=seed.count(v as usize) as u64;
            let mut temporary=0;
            for dir in [false,true] {
                if (self.reader.layout==Layout::EdgeList || dir!=stored_in)
                    && q.incoming.contains(&(dir^rev)) {temporary+=1;}
            }
            count*(1+n as u64*e.div_ceil(v.max(1)))+temporary*(v+e)
        };
        let reverse=!branched && match (left.id,right.id) {
            (None,Some(_))=>true,
            (Some(_),None)=>false,
            _ if left.key.is_some() || right.key.is_some()=>{
                let (a,b)=(cost(&left,false),cost(&right,true));
                b<a || (a==b && prefer_reverse)
            }
            _=>prefer_reverse,
        };
        let seed=if reverse {&right} else {&left};
        let mut plan=Plan {reader:self.reader,q:&q,scores:Scores::new(g,&q)?,
            reverse,temp:[None,None]};
        let mut description=plan.prepare()?;
        if seed.id.is_some() {description.push_str(" (ID lookup)");}
        else if let Some(name)=seed.key {description.push_str(&format!(" (index {name})"));}
        if left.key.is_some() || right.key.is_some() {
            description.push_str(&format!(" cost={}/{}",cost(&left,false),cost(&right,true)));
        }
        let starts=seed.positions(g);
        let depths=q.depth.clone().unwrap_or(n..=n);
        let run=|chunk:&[usize],out:&mut Collector<'_>|->Result<()> {
            let mut path=Vec::with_capacity(17);
            for depth in depths.clone() {
                for &i in chunk {
                    path.clear();
                    path.push(i);
                    plan.walk(depth,&mut path,out)?;
                }
            }
            Ok(())
        };
        let threads=self.threads.min(starts.len());
        let results=Mutex::new(Results::default());
        let inspections=AtomicUsize::new(0);
        let collector=||Collector {results:&results,inspections:&inspections,budget:self.budget};
        if threads<=1 {
            run(&starts,&mut collector())?;
        } else {
            let chunks=starts.chunks(starts.len().div_ceil(threads));
            description.push_str(&format!(" workers={}",chunks.len()));
            thread::scope(|scope|->Result<()> {
                let mut jobs=vec![];
                for chunk in chunks {
                    jobs.push(thread::Builder::new().spawn_scoped(scope,||run(chunk,&mut collector()))?);
                }
                for job in jobs {
                    job.join().map_err(|_|error("query worker failed"))??;
                }
                Ok(())
            })?;
        }
        let mut out=results.into_inner().map_err(|_|error("query interrupted"))?;
        out.inspected=inspections.into_inner();
        out.finish(q,description)
    }
}

pub(super) trait Sink {
    fn inspect(&mut self,n:usize)->Result<()>;
    fn record(&mut self,q:&Query,b:Binding<'_>)->Result<()>;
}

struct Collector<'a> {
    results:&'a Mutex<Results>,
    inspections:&'a AtomicUsize,
    budget:usize,
}

impl Sink for Collector<'_> {
    fn inspect(&mut self,n:usize)->Result<()> {
        if self.inspections.fetch_add(n,Relaxed)+n>self.budget {
            return Err(error("edge inspection budget exceeded"));
        }
        Ok(())
    }
    fn record(&mut self,q:&Query,b:Binding<'_>)->Result<()> {
        for Test(e,op,v) in &q.tests {
            if !compare(&b.eval(e),op,v) {return Ok(());}
        }
        self.results.lock().map_err(|_|error("query interrupted"))?.record(q,b)
    }
}
