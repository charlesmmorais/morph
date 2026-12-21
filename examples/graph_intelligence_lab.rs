//! EXP-009. Two million directed edges, including parallel edges.
use morph_format::{graph::*,identity};
use std::{io,time::Instant};

fn attrs() -> Attributes { Attributes { label:"x".into(),properties:vec![] } }

fn main() -> io::Result<()> {
    let n = 32_768u64;
    let m = 2_000_000u64;
    let start = Instant::now();
    let vertices = (1..=n).map(|id| Vertex { id,attrs:attrs() }).collect();
    let edges = (0..m).map(|i| Edge {
        id:i+1,src:i%n+1,dst:(i+1+(i/n)%31)%n+1,attrs:attrs(),
    }).collect();
    let g = Graph::new(vertices,edges)?;
    let build = start.elapsed().as_micros();
    let id = identity::logical_id(&g)?;
    let mut a = Reader::build(g,Layout::EdgeList).analytics();
    println!("phase,us,index_bytes,result");
    println!("graph,{build},0,{m}");
    macro_rules! measure {
        ($name:literal,$expr:expr) => {{
            let start = Instant::now();
            let value = $expr;
            let us = start.elapsed().as_micros();
            println!("{},{us},{},{}",$name,a.index_bytes(),value);
            value
        }}
    }
    measure!("csr",{ a.prepare(Direction::Out); a.index_bytes() });
    measure!("csc",{ a.prepare(Direction::In); a.index_bytes() });
    assert_eq!(a.index_bytes(),8*(n+m+1) as usize);
    assert_eq!(measure!("bfs",a.bfs(1,Direction::Out)?.len()),n as usize);
    assert_eq!(measure!("dfs",a.dfs(1,Direction::In)?.len()),n as usize);
    assert_eq!(measure!("hops",a.shortest_path(1,n)?.unwrap().edges.len()),1057);
    assert!(measure!("cycle",a.has_cycle()));
    assert_eq!(measure!("components",a.weak_components().len()),1);
    assert_eq!(measure!("degree_sum",a.degrees().iter().map(|d| d.incoming+d.outgoing).sum::<usize>()),2*m as usize);
    let start = Instant::now();
    let communities = a.communities(4)?;
    println!("communities,{},{},{}",start.elapsed().as_micros(),a.index_bytes(),communities.groups.len());
    eprintln!("labels groups={} passes={} converged={}",communities.groups.len(),communities.passes,communities.converged);
    assert_eq!(communities.groups.iter().map(Vec::len).sum::<usize>(),n as usize);
    a.reset_workload();
    for i in 1..=64 { a.incident(i,Direction::In)?; }
    let r = a.into_adapted(8);
    assert_eq!(r.layout(),Layout::Csc);
    let bytes = r.encode()?;
    println!("file_bytes,0,0,{}",bytes.len());
    drop(r);
    let loaded = Reader::open(&bytes,id)?;
    assert_eq!(loaded.graph().edges().len(),m as usize);
    Ok(())
}
