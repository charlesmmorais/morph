//! Read-only JSON interface for Graph Query.
use morph_format::{graph::*,identity};
use serde_json::json;
use std::{env,fs::File,io::{self,Read,Write}};

fn demo() -> io::Result<Reader> {
    let names=["Aurora","Boreal","Cais","Duna"];
    let vertices=names.iter().enumerate().map(|(i,name)| Vertex {
        id:i as u64+1,attrs:Attributes {label:"Empresa".into(),
            properties:vec![("nome".into(),Value::Text(name.to_string()))]},
    }).collect();
    let edges=[(1,2,40),(1,3,25),(2,3,60),(3,4,35),(4,2,10)].into_iter()
        .enumerate().map(|(i,(src,dst,p))| Edge {
            id:10+i as u64,src,dst,attrs:Attributes {label:"PARTICIPA".into(),
                properties:vec![("percentual".into(),Value::Integer(p))]},
        }).collect();
    Ok(Reader::build(Graph::new(vertices,edges)?,Layout::Csr))
}

fn main() -> Result<(),Box<dyn std::error::Error>> {
    let args:Vec<_>=env::args().skip(1).collect();
    let mut args=args.as_slice();
    let mut indexes=Vec::new();
    let mut workers=1;
    while let [flag,value,rest @ ..]=args {
        match flag.as_str() {
            "--index"=>indexes.push(value),
            "--workers"=>workers=value.parse()?,
            _=>break,
        }
        args=rest;
    }
    let usage="morph-query --demo 'MATCH (a) RETURN ID(a)' | morph-query FILE MLID_HEX QUERY";
    let (reader,query)=match args {
        [flag] if flag=="--help" => {println!("{usage}\nOptions before input: --index PROPERTY (repeatable), --workers 1..16");return Ok(());}
        [flag,q] if flag=="--demo" => (demo()?,q),
        [path,hex,q] => {
            if hex.len()!=64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("expected a trusted 64-digit graph MLID".into());
            }
            let mut id=[0u8;32];
            for (i,b) in id.iter_mut().enumerate() { *b=u8::from_str_radix(&hex[2*i..2*i+2],16)?; }
            let mut data=Vec::new();
            File::open(path)?.take(96<<20).read_to_end(&mut data)?;
            (Reader::open(&data,id)?,q)
        }
        _=>return Err(usage.into()),
    };
    let mut session=query::Session::new(&reader);
    session.workers(workers)?;
    for key in indexes {session.index_vertex(key)?;}
    let result=session.query(query)?;
    let id=identity::logical_id(reader.graph())?;
    let hex:String=id.iter().map(|x| format!("{x:02x}")).collect();
    let mut stdout=io::stdout().lock();
    serde_json::to_writer(&mut stdout,&json!({"mlid":hex,"columns":result.columns,
        "rows":result.rows,"plan":result.plan,"inspected":result.inspected,
        "matched":result.matched,"truncated":result.truncated}))?;
    writeln!(stdout)?;
    Ok(())
}
