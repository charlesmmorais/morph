//! Conversion and point reads on immutable MORPH013 graphs.
use morph_format::{graph::{*,storage::*},identity::{hex,Id}};
use serde_json::{json,Value as Json};
use std::{env,fs::File,io::{self,Read,Write}};

const USAGE:&str="morph-storage convert FILE012 MLID_HEX NEW013 [SEGMENT_SIZE]
morph-storage index FILE013 RECEIPT.json PROPERTY NEW_INDEX
morph-storage query FILE013 RECEIPT.json QUERY [WORKERS [INDEX SHA256]]
morph-storage audit FILE013 RECEIPT.json
morph-storage vertex|edge|out|in FILE013 RECEIPT.json ID";

fn parse(s:&str)->io::Result<Id> {
    if s.len()!=64 || !s.bytes().all(|c|c.is_ascii_hexdigit()) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,"expected 64 hex digits"));
    }
    let mut id=[0;32];
    for (i,v) in id.iter_mut().enumerate() {
        *v=u8::from_str_radix(&s[2*i..2*i+2],16).map_err(|_|io::ErrorKind::InvalidInput)?;
    }
    Ok(id)
}

fn attrs(a:Attributes)->Json {
    let mut props=serde_json::Map::new();
    for (key,v) in a.properties {
        props.insert(key,match v {
            Value::Null=>Json::Null,Value::Text(s)=>s.into(),Value::Integer(x)=>x.into(),
            Value::Bool(b)=>b.into(),Value::Reference(id)=>json!({"ref":id}),
        });
    }
    json!({"label":a.label,"properties":props})
}

fn edge(e:Edge)->Json {
    json!({"id":e.id,"src":e.src,"dst":e.dst,"attrs":attrs(e.attrs)})
}

fn main()->Result<(),Box<dyn std::error::Error>> {
    let a:Vec<_>=env::args().skip(1).collect();
    if a.len()==1 && a[0]=="--help" {println!("{USAGE}");return Ok(());}
    let mut stdout=io::stdout().lock();
    if matches!(a.len(),4|5) && a[0]=="convert" {
        let mut data=vec![];
        File::open(&a[1])?.take(96<<20).read_to_end(&mut data)?;
        let old=Reader::open(&data,parse(&a[2])?)?;
        let g=old.graph();
        let size=a.get(4).map(|s|s.parse()).transpose()?.unwrap_or(1_000_000);
        let r=create(&a[3],g.vertices(),g.edges().len() as u32,g.edges().iter().cloned(),size)?;
        writeln!(stdout,"{}",json!({"mlid":hex(&r.mlid),"root":hex(&r.root)}))?;
        return Ok(());
    }
    if !matches!(a.len(),3..=7) {return Err(USAGE.into());}
    let mut input=Vec::new();
    File::open(&a[2])?.take(65537).read_to_end(&mut input)?;
    if input.len()>65536 {return Err("receipt too large".into());}
    let data:Json=serde_json::from_slice(&input)?;
    let receipt=Receipt{mlid:parse(data["mlid"].as_str().ok_or("missing mlid")?)?,
        root:parse(data["root"].as_str().ok_or("missing root")?)?};
    if a[0]=="index" && a.len()==5 {
        let mut session=query::DiskSession::open(&a[1],receipt,1)?;
        let digest=session.build_index(&a[3],&a[4])?;
        writeln!(stdout,"{}",hex(&digest))?;
        return Ok(());
    }
    if a[0]=="query" && matches!(a.len(),4|5|7) {
        let workers=a.get(4).map(|s|s.parse()).transpose()?.unwrap_or(1);
        let mut session=query::DiskSession::open(&a[1],receipt,workers)?;
        if a.len()==7 {session.attach_index(&a[5],parse(&a[6])?)?;}
        let r=session.query(&a[3])?;
        let o=r.output;
        writeln!(stdout,"{}",json!({"mlid":hex(&receipt.mlid),"columns":o.columns,"rows":o.rows,
            "plan":o.plan,"matched":o.matched,"inspected":o.inspected,"truncated":o.truncated,
            "workers":r.workers,"page_reads":r.page_reads,"page_hits":r.page_hits,
            "bytes_read":r.bytes_read,"cache_pages":r.cache_pages}))?;
        return Ok(());
    }
    if a.len()>4 {return Err(USAGE.into());}
    let mut store=Store::open(&a[1],receipt,64)?;
    let id=a.get(3).map(|s|s.parse::<u64>()).transpose()?;
    let value=match (a[0].as_str(),id) {
        ("audit",None)=>{
            store.audit()?;
            json!({"verified":true,"vertices":store.counts().0,"edges":store.counts().1})
        }
        ("vertex",Some(v))=>store.vertex(v)?.map(|x|json!({"id":x.id,"attrs":attrs(x.attrs)})).unwrap_or(Json::Null),
        ("edge",Some(e))=>store.edge(e)?.map(edge).unwrap_or(Json::Null),
        ("in"|"out",Some(v))=>{
            let d=if a[0]=="in" {Direction::In} else {Direction::Out};
            let mut status=Ok(());
            store.visit(v,d,|e|{
                status=writeln!(stdout,"{}",edge(e));
                status.is_ok()
            })?;
            status?;
            return Ok(());
        }
        _=>return Err(USAGE.into()),
    };
    writeln!(stdout,"{value}")?;
    Ok(())
}
