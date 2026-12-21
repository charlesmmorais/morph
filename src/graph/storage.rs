//! MORPH013. Immutable page-authenticated graph segments with CSR and CSC.
use super::{bad,Attributes,Direction,Edge,Id,Input,Vertex};
use sha2::{Digest,Sha256};
use std::{collections::VecDeque,fs::{File,OpenOptions},io::{self,Read,Seek,SeekFrom,Write},path::Path};

const MAGIC:&[u8;8]=b"MORPH013";
pub const PAGE:usize=65536;
const MAX_BODY:u64=32<<30;
const RECORD:usize=1<<20;
const MAX_SEGMENTS:usize=4096;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Receipt {
    pub mlid:Id,
    /// Obtain this commitment from the writer or a trusted manifest.
    pub root:Id,
}

fn logical(n:u32,m:u32)->Sha256 {
    let mut h=Sha256::new();
    h.update(b"MORPH:MLID:v1\0");
    for x in [2,1,n,m] {h.update(x.to_le_bytes());}
    h
}
fn commitment(body:u64,dir:&[u8])->Id {
    let mut h=Sha256::new();
    h.update(b"MORPH013:DIR\0");
    h.update(body.to_le_bytes());
    h.update(dir);
    h.finalize().into()
}

struct Pages<'a> {
    file:&'a mut File,
    pos:u64,
    buf:Vec<u8>,
    hashes:Vec<u8>,
}

impl Pages<'_> {
    fn flush(&mut self)->io::Result<()> {
        if !self.buf.is_empty() {
            self.file.write_all(&self.buf)?;
            self.hashes.extend(Sha256::digest(&self.buf));
            self.buf.clear();
        }
        Ok(())
    }
    fn put(&mut self,mut bytes:&[u8])->io::Result<()> {
        self.pos+=bytes.len() as u64;
        if self.pos>MAX_BODY {return Err(bad());}
        while !bytes.is_empty() {
            let (a,b)=bytes.split_at(bytes.len().min(PAGE-self.buf.len()));
            self.buf.extend_from_slice(a);
            bytes=b;
            if self.buf.len()==PAGE {self.flush()?;}
        }
        Ok(())
    }
    fn index(&mut self,n:usize,owners:&[u32])->io::Result<()> {
        let mut offsets=vec![0u32;n+1];
        for &v in owners {offsets[v as usize+1]+=1;}
        for i in 1..=n {offsets[i]+=offsets[i-1];}
        for &x in &offsets {self.put(&x.to_le_bytes())?;}
        let mut slots=vec![0u32;owners.len()];
        for (i,&v) in owners.iter().enumerate() {
            let pos=&mut offsets[v as usize];
            slots[*pos as usize]=i as u32;
            *pos+=1;
        }
        for x in slots {self.put(&x.to_le_bytes())?;}
        Ok(())
    }
}

fn record(bytes:&mut Vec<u8>,ids:&[u64],attrs:&Attributes)->io::Result<()> {
    bytes.clear();
    for id in ids {bytes.extend(id.to_le_bytes());}
    attrs.encode(bytes)?;
    if bytes.len()>RECORD {return Err(bad());}
    Ok(())
}

/// Create a new file from strictly increasing IDs and sorted attribute keys.
/// The declared count lets us hash the exact canonical prefix in one pass.
pub fn create(path:impl AsRef<Path>,vertices:&[Vertex],m:u32,
    edges:impl IntoIterator<Item=Edge>,segment_size:u32)->io::Result<Receipt> {
    let path=path.as_ref();
    if vertices.len()>1_000_000 || m>100_000_000 || !(1..=1_000_000).contains(&segment_size)
        || m.div_ceil(segment_size)>MAX_SEGMENTS as u32 {return Err(bad());}
    let mut file=OpenOptions::new().write(true).create_new(true).open(path)?;
    let result=write_graph(&mut file,vertices,m,edges.into_iter(),segment_size);
    drop(file);
    if result.is_err() {let _=std::fs::remove_file(path);}
    result
}

fn write_graph(file:&mut File,vertices:&[Vertex],m:u32,mut edges:impl Iterator<Item=Edge>,
    segment_size:u32)->io::Result<Receipt> {
    let n=vertices.len();
    let mut h=logical(n as u32,m);
    let mut p=Pages{file,pos:0,buf:Vec::with_capacity(PAGE),hashes:vec![]};
    p.put(MAGIC)?;
    let mut bytes=Vec::new();
    let mut table=Vec::with_capacity(n);
    let mut prev=0;
    for v in vertices {
        if v.id<=prev {return Err(bad());}
        prev=v.id;
        table.push((v.id,p.pos));
        record(&mut bytes,&[v.id],&v.attrs)?;
        h.update(&bytes);
        p.put(&bytes)?;
    }
    let vt=p.pos;
    for (id,pos) in &table {p.put(&id.to_le_bytes())?; p.put(&pos.to_le_bytes())?;}
    let rank=|id:u64|table.binary_search_by_key(&id,|e|e.0).map(|i|i as u32).map_err(|_|bad());
    let mut meta=Vec::new();
    let mut left=m;
    prev=0;
    while left>0 {
        let k=left.min(segment_size);
        let mut offsets=Vec::with_capacity(k as usize+1);
        let mut src=Vec::with_capacity(k as usize);
        let mut dst=Vec::with_capacity(k as usize);
        for _ in 0..k {
            let e=edges.next().ok_or_else(bad)?;
            if e.id<=prev {return Err(bad());}
            prev=e.id;
            src.push(rank(e.src)?);
            dst.push(rank(e.dst)?);
            offsets.push(p.pos);
            record(&mut bytes,&[e.id,e.src,e.dst],&e.attrs)?;
            h.update(&bytes);
            p.put(&bytes)?;
        }
        meta.extend(k.to_le_bytes());
        meta.extend(p.pos.to_le_bytes());
        offsets.push(p.pos);
        for pos in offsets {p.put(&pos.to_le_bytes())?;}
        for owners in [&src,&dst] {
            meta.extend(owners.iter().min().ok_or_else(bad)?.to_le_bytes());
            meta.extend(owners.iter().max().ok_or_else(bad)?.to_le_bytes());
            p.index(n,owners)?;
        }
        left-=k;
    }
    if edges.next().is_some() {return Err(bad());}
    p.flush()?;
    let mlid:Id=h.finalize().into();
    let mut dir=Vec::new();
    dir.extend((n as u32).to_le_bytes());
    dir.extend(m.to_le_bytes());
    dir.extend(mlid);
    dir.extend(vt.to_le_bytes());
    dir.extend(m.div_ceil(segment_size).to_le_bytes());
    dir.extend(meta);
    dir.extend(p.hashes);
    let root=commitment(p.pos,&dir);
    p.file.write_all(&dir)?;
    p.file.write_all(&(dir.len() as u64).to_le_bytes())?;
    p.file.write_all(MAGIC)?;
    p.file.sync_all()?;
    Ok(Receipt{mlid,root})
}

#[derive(Clone,Copy)]
struct Segment {
    k:u32,table:u64,lo:[u32;2],hi:[u32;2],start:u64,
}
impl Segment {
    fn index(&self,n:u32,d:usize)->u64 {
        self.table+8*(self.k as u64+1)+d as u64*4*(n as u64+1+self.k as u64)
    }
}

#[derive(Default,Clone,Copy,Debug)]
pub struct Stats {pub hits:u64,pub misses:u64,pub bytes:u64}

pub struct Store {
    file:File,body:u64,n:u32,m:u32,vt:u64,segments:Vec<Segment>,mlid:Id,
    // Optional bounded history of evicted page numbers for query sessions.
    ghost:Vec<u64>,ceiling:usize,
    hashes:Vec<u8>,capacity:usize,cache:VecDeque<(u64,Vec<u8>)>,stats:Stats,
}

impl Store {
    /// Authenticate metadata at open. Payload pages are verified on first use.
    pub fn open(path:impl AsRef<Path>,expected:Receipt,capacity:usize)->io::Result<Self> {
        if !(1..=4096).contains(&capacity) {return Err(bad());}
        let mut file=File::open(path)?;
        let end=file.seek(SeekFrom::End(-16))?;
        let mut footer=[0;16];
        file.read_exact(&mut footer)?;
        let len=Input(&footer).id()?;
        let body=end.checked_sub(len).ok_or_else(bad)?;
        if &footer[8..]!=MAGIC || !(8..=MAX_BODY).contains(&body) || len>17<<20 {return Err(bad());}
        file.seek(SeekFrom::Start(body))?;
        let mut dir=vec![0;len as usize];
        file.read_exact(&mut dir)?;
        if commitment(body,&dir)!=expected.root {return Err(bad());}
        let mut r=Input(&dir);
        let n=r.num()? as u32;
        let m=r.num()? as u32;
        let mlid:Id=r.fixed()?;
        let vt=r.id()?;
        let count=r.num()?;
        if n>1_000_000 || m>100_000_000 || mlid!=expected.mlid || !(8..=body).contains(&vt)
            || count>MAX_SEGMENTS {return Err(bad());}
        let mut segments=Vec::new();
        let mut start=vt+16*n as u64;
        let mut total=0u64;
        for _ in 0..count {
            let k=r.num()? as u32;
            let table=r.id()?;
            let (a,b,c,d)=(r.num()? as u32,r.num()? as u32,r.num()? as u32,r.num()? as u32);
            if !(1..=1_000_000).contains(&k) || table<=start || table>body
                || a>b || b>=n || c>d || d>=n {return Err(bad());}
            let s=Segment{k,table,lo:[a,c],hi:[b,d],start};
            total+=k as u64;
            start=s.index(n,2);
            segments.push(s);
        }
        if start!=body || total!=m as u64 || r.0.len()!=32*body.div_ceil(PAGE as u64) as usize {
            return Err(bad());
        }
        let mut out=Self{file,body,n,m,vt,segments,mlid,hashes:r.0.to_vec(),
            capacity,ghost:Vec::new(),ceiling:capacity,cache:VecDeque::new(),stats:Stats::default()};
        if out.read(0,8)?.as_slice()!=MAGIC {return Err(bad());}
        Ok(out)
    }

    pub fn counts(&self)->(u32,u32) {(self.n,self.m)}
    pub fn stats(&self)->Stats {self.stats}
    pub fn cached_pages(&self)->usize {self.cache.len()}

    pub(super) fn adaptive(&mut self,ceiling:usize) {
        self.ceiling=ceiling;
        self.ghost=vec![u64::MAX;2*ceiling];
    }
    pub(super) fn capacity(&self)->usize {self.capacity}
    pub(super) fn segments(&self)->usize {self.segments.len()}
    pub(super) fn vertex_id(&mut self,rank:u32)->io::Result<u64> {
        if rank>=self.n {return Err(bad());}
        self.u64_at(self.vt+16*rank as u64)
    }

    fn page(&mut self,i:u64)->io::Result<&[u8]> {
        if let Some(j)=self.cache.iter().position(|x|x.0==i) {
            self.stats.hits+=1;
            if j!=0 {
                let item=self.cache.remove(j).ok_or_else(bad)?;
                self.cache.push_front(item);
            }
        } else {
            let pos=i*PAGE as u64;
            let len=(self.body-pos).min(PAGE as u64) as usize;
            let mut buf=vec![0;len];
            self.file.seek(SeekFrom::Start(pos))?;
            self.file.read_exact(&mut buf)?;
            let j=i as usize*32;
            if Sha256::digest(&buf)[..]!=self.hashes[j..j+32] {return Err(bad());}
            self.stats.misses+=1;
            self.stats.bytes+=len as u64;
            if !self.ghost.is_empty() {
                let slot=i as usize%self.ghost.len();
                if self.ghost[slot]==i {
                    self.capacity=(self.capacity*2).min(self.ceiling);
                    self.ghost[slot]=u64::MAX;
                }
            }
            if self.cache.len()==self.capacity {
                if let Some((old,_))=self.cache.pop_back() {
                    let n=self.ghost.len();
                    if n>0 {self.ghost[old as usize%n]=old;}
                }
            }
            self.cache.push_front((i,buf));
        }
        Ok(&self.cache[0].1)
    }

    fn read(&mut self,mut pos:u64,len:usize)->io::Result<Vec<u8>> {
        if len>RECORD || pos>self.body || len as u64>self.body-pos {return Err(bad());}
        let mut out=Vec::with_capacity(len);
        while out.len()<len {
            let off=(pos%PAGE as u64) as usize;
            let page=self.page(pos/PAGE as u64)?;
            let take=(page.len()-off).min(len-out.len());
            out.extend_from_slice(&page[off..off+take]);
            pos+=take as u64;
        }
        Ok(out)
    }

    fn u64_at(&mut self,pos:u64)->io::Result<u64> {Input(&self.read(pos,8)?).id()}
    fn u32_at(&mut self,pos:u64)->io::Result<u32> {Ok(Input(&self.read(pos,4)?).num()? as u32)}

    fn rank(&mut self,id:u64)->io::Result<Option<u32>> {
        let (mut lo,mut hi)=(0,self.n);
        while lo<hi {
            let mid=lo+(hi-lo)/2;
            match self.u64_at(self.vt+16*mid as u64)?.cmp(&id) {
                std::cmp::Ordering::Equal=>return Ok(Some(mid)),
                std::cmp::Ordering::Less=>lo=mid+1,
                std::cmp::Ordering::Greater=>hi=mid,
            }
        }
        Ok(None)
    }

    pub fn vertex(&mut self,id:u64)->io::Result<Option<Vertex>> {
        let Some(i)=self.rank(id)? else {return Ok(None)};
        let at=self.vt+16*i as u64+8;
        let a=self.u64_at(at)?;
        let b=if i+1==self.n {self.vt} else {self.u64_at(at+16)?};
        if a<8 || b>self.vt || b<=a || b-a>RECORD as u64 {return Err(bad());}
        let bytes=self.read(a,(b-a) as usize)?;
        let mut r=Input(&bytes);
        if r.id()?!=id {return Err(bad());}
        let attrs=r.attrs()?;
        if !r.0.is_empty() {return Err(bad());}
        Ok(Some(Vertex{id,attrs}))
    }

    fn decode(&mut self,s:Segment,slot:u32)->io::Result<Edge> {
        if slot>=s.k {return Err(bad());}
        let at=s.table+8*slot as u64;
        let a=self.u64_at(at)?;
        let b=self.u64_at(at+8)?;
        if a<s.start || b>s.table || b<=a || b-a>RECORD as u64 {return Err(bad());}
        let bytes=self.read(a,(b-a) as usize)?;
        let mut r=Input(&bytes);
        let e=Edge{id:r.id()?,src:r.id()?,dst:r.id()?,attrs:r.attrs()?};
        if !r.0.is_empty() {return Err(bad());}
        Ok(e)
    }

    pub fn edge(&mut self,id:u64)->io::Result<Option<Edge>> {
        for i in 0..self.segments.len() {
            let s=self.segments[i];
            if self.u64_at(s.start)?>id {break;}
            let last=self.u64_at(s.table+8*(s.k-1) as u64)?;
            if self.u64_at(last)?<id {continue;}
            let (mut lo,mut hi)=(0,s.k);
            while lo<hi {
                let mid=(lo+hi)/2;
                let pos=self.u64_at(s.table+8*mid as u64)?;
                match self.u64_at(pos)?.cmp(&id) {
                    std::cmp::Ordering::Equal=>return self.decode(s,mid).map(Some),
                    std::cmp::Ordering::Less=>lo=mid+1,
                    std::cmp::Ordering::Greater=>hi=mid,
                }
            }
            break;
        }
        Ok(None)
    }

    /// Stream incident edges by ID. Return false from the callback to stop.
    pub fn visit(&mut self,id:u64,direction:Direction,mut f:impl FnMut(Edge)->bool)->io::Result<u64> {
        self.visit_part(id,direction,(0,1),|_,e|Ok(f(e)))
    }

    fn row(&mut self,s:Segment,rank:u32,d:usize)->io::Result<Option<(u64,u32,u32)>> {
        if rank<s.lo[d] || rank>s.hi[d] {return Ok(None);}
        let at=s.index(self.n,d);
        let row=at+4*rank as u64;
        let a=self.u32_at(row)?;
        let b=self.u32_at(row+4)?;
        if a>b || b>s.k {return Err(bad());}
        Ok(Some((at+4*(self.n as u64+1),a,b)))
    }

    // Estimate row pages, slot pages and one record lookup per candidate.
    pub(super) fn page_cost(&mut self,id:u64,incoming:bool)->io::Result<u64> {
        let Some(rank)=self.rank(id)? else {return Ok(1)};
        let mut cost=1;
        for i in 0..self.segments.len() {
            if let Some((base,a,b))=self.row(self.segments[i],rank,incoming as usize)? {
                cost+=1;
                if b>a {
                    let page=|j:u32|(base+4*j as u64)/PAGE as u64;
                    cost+=page(b-1)-page(a)+1+(b-a) as u64;
                }
            }
        }
        Ok(cost)
    }

    pub(super) fn visit_part(&mut self,id:u64,direction:Direction,part:(usize,usize),
        mut f:impl FnMut(&mut Self,Edge)->io::Result<bool>)->io::Result<u64> {
        let Some(rank)=self.rank(id)? else {return Ok(0)};
        let d=usize::from(direction==Direction::In);
        let mut count=0;
        for i in (part.0..self.segments.len()).step_by(part.1) {
            let s=self.segments[i];
            let Some((base,a,b))=self.row(s,rank,d)? else {continue};
            for j in a..b {
                let slot=self.u32_at(base+4*j as u64)?;
                let e=self.decode(s,slot)?;
                if (if d==0 {e.src} else {e.dst})!=id {return Err(bad());}
                count+=1;
                if !f(self,e)? {return Ok(count);}
            }
        }
        Ok(count)
    }

    /// Audit every page and recompute the canonical MLID without collecting records.
    pub fn audit(&mut self)->io::Result<()> {
        self.cache.clear();
        let mut h=logical(self.n,self.m);
        let mut pos=0u64;
        let mut ranges=vec![(8,self.vt)];
        ranges.extend(self.segments.iter().map(|s|(s.start,s.table)));
        let mut ranges=ranges.into_iter().peekable();
        while pos<self.body {
            let page=self.page(pos/PAGE as u64)?;
            let end=pos+page.len() as u64;
            while let Some(&(a,b))=ranges.peek() {
                if a>=end {break;}
                h.update(&page[(a.max(pos)-pos) as usize..(b.min(end)-pos) as usize]);
                if b>end {break;}
                ranges.next();
            }
            pos=end;
        }
        if h.finalize()[..]!=self.mlid {return Err(bad());}
        Ok(())
    }
}
