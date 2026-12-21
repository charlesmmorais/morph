//! EXP-014. Execute against EXP-013 files and a preferential ownership network.
use morph_format::{graph::{*,storage::*,query::DiskSession},identity::{hex,Id}};
use serde_json::{json,Value as Json};
use std::{env,fs,io,path::Path,time::Instant};

fn rss()->Option<u64> {
    fs::read_to_string("/proc/self/status").ok()?.lines()
        .find(|s|s.starts_with("VmHWM:"))?.split_whitespace().nth(1)?.parse().ok()
}

fn parse(s:&Json)->Id {
    let s=s.as_str().unwrap();
    std::array::from_fn(|i|u8::from_str_radix(&s[2*i..2*i+2],16).unwrap())
}

fn measure(s:&mut DiskSession,q:&str,expected:&Json)->io::Result<Json> {
    let mut samples=vec![];
    let mut plan=String::new();
    for _ in 0..6 {
        let t=Instant::now();
        let r=s.query(q)?;
        let ns=t.elapsed().as_nanos() as u64;
        assert_eq!(json!(r.output.rows),*expected);
        assert!(!r.output.truncated);
        plan=r.output.plan;
        samples.push(json!([ns,r.output.inspected,r.output.matched,r.page_reads,
            r.bytes_read,r.cache_pages]));
    }
    Ok(json!({"query":q,"plan":plan,"rows":expected,"samples":samples}))
}

fn ring(path:&str,receipt:&str)->io::Result<()> {
    let meta:Json=serde_json::from_slice(&fs::read(receipt)?)?;
    let r=Receipt{mlid:parse(&meta["mlid"]),root:parse(&meta["root"])};
    let d=meta["degree"].as_u64().unwrap();
    let mut s=DiskSession::open(path,r,1)?;
    let q="MATCH (a)-[r]->(b) WHERE ID(b)=50001 RETURN COUNT(*),SUM(ID(r))";
    let incoming=measure(&mut s,q,&json!([[d,meta["in_sum"]]]))?;
    let q="MATCH (a)-[]->(b)-[]->(c) WHERE ID(a)=50001 AND ID(b)=50002 RETURN COUNT(*),MIN(ID(c)),MAX(ID(c))";
    let paths=measure(&mut s,q,&json!([[d,50003,50002+d]]))?;
    drop(s);
    let mut p=DiskSession::open(path,r,4)?;
    let parallel=measure(&mut p,q,&json!([[d,50003,50002+d]]))?;
    println!("{}",json!({"experiment":"EXP-014","kind":"ring","edges":meta["edges"],
        "mlid":meta["mlid"],"incoming":incoming,"paths":paths,"parallel":parallel,"peak_kib":rss()}));
    Ok(())
}

fn companies(path:&str)->io::Result<()> {
    let n=20_000u64;
    let mut state=1729u64;
    let mut draw=||{
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state>>16
    };
    let vertices:Vec<_>=(1..=n).map(|id|Vertex{id,attrs:Attributes{label:"Empresa".into(),
        properties:vec![("setor".into(),Value::Integer((id%100) as i64))]}}).collect();
    let mut edges=vec![];
    // Each new firm has four distinct older shareholders. Existing stakes
    // increase the probability of receiving a new stake.
    let mut pool:Vec<u64>=(1..=4).collect();
    let mut degrees=vec![0u64;n as usize];
    for dst in 5..=n {
        let mut chosen=Vec::new();
        while chosen.len()<4 {
            let src=pool[draw() as usize%pool.len()];
            if !chosen.contains(&src) {chosen.push(src);}
        }
        for (j,&src) in chosen.iter().enumerate() {
            degrees[src as usize-1]+=1;
            edges.push(Edge{id:edges.len() as u64+1,src,dst,attrs:Attributes{
                label:"PARTICIPA".into(),properties:vec![("percentual".into(),Value::Integer([40,30,20,10][j]))]}});
        }
        pool.extend(chosen);
        pool.push(dst);
    }
    let m=edges.len();
    degrees.sort_unstable();
    let receipt=create(path,&vertices,m as u32,edges.iter().cloned(),5000)?;
    let memory=Reader::build(Graph::new(vertices,edges)?,Layout::Csc);
    let q="MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa) WHERE b.setor=7 AND r.percentual>25 RETURN COUNT(*), SUM(r.percentual)";
    let expected=json!(memory.query(q)?.rows);
    assert_eq!(expected,json!([[400,14000]]));
    let two="MATCH (a)-[]->(b)-[]->(c) WHERE c.setor=7 RETURN COUNT(*)";
    let expected_two=json!(memory.query(two)?.rows);
    drop(memory);
    let mut s=DiskSession::open(path,receipt,1)?;
    let scan=measure(&mut s,q,&expected)?;
    let index=Path::new(path).with_extension("idx");
    let t=Instant::now();
    let hash=s.build_index("setor",&index)?;
    let build_ns=t.elapsed().as_nanos() as u64;
    drop(s);
    let mut s=DiskSession::open(path,receipt,1)?;
    let t=Instant::now();
    s.attach_index(&index,hash)?;
    let attach_ns=t.elapsed().as_nanos() as u64;
    let indexed=measure(&mut s,q,&expected)?;
    let paths=measure(&mut s,two,&expected_two)?;
    let mut p=DiskSession::open(path,receipt,4)?;
    p.attach_index(&index,hash)?;
    let parallel=measure(&mut p,two,&expected_two)?;
    println!("{}",json!({"experiment":"EXP-014","kind":"companies","vertices":n,"edges":m,
        "mlid":hex(&receipt.mlid),"root":hex(&receipt.root),"index":hex(&hash),
        "index_bytes":fs::metadata(index)?.len(),"build_ns":build_ns,"attach_ns":attach_ns,
        "out_degree_p50":degrees[9999],"out_degree_p99":degrees[19799],"out_degree_max":degrees[19999],
        "scan":scan,"indexed":indexed,"paths":paths,"parallel":parallel}));
    Ok(())
}

fn main()->io::Result<()> {
    let a:Vec<_>=env::args().collect();
    match a.as_slice() {
        [_,path,receipt]=>ring(path,receipt),
        [_,path]=>companies(path),
        _=>Err(io::Error::other("execution_lab NEW_FILE | GRAPH RECEIPT")),
    }
}
