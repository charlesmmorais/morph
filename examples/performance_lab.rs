//! EXP-012. One graph, identical query, four physical plans.
use morph_format::graph::{*,query::Session};
use serde_json::json;
use std::{io,time::Instant};

fn peak_kib()->Option<u64> {
    std::fs::read_to_string("/proc/self/status").ok()?.lines()
        .find(|s|s.starts_with("VmHWM:"))?.split_whitespace().nth(1)?.parse().ok()
}

fn main()->io::Result<()> {
    let large=std::env::args().nth(1).as_deref()==Some("--large");
    let n=if large {100_000u64} else {10_000};
    let degree=if large {100} else {10};
    let t=Instant::now();
    let vertices=(1..=n).map(|id| Vertex{id,attrs:Attributes{label:"V".into(),
        properties:vec![("bucket".into(),Value::Integer((id%1000) as i64))]}}).collect();
    let edges=(0..n*degree).map(|i|Edge{id:i+1,src:i/degree+1,
        dst:(i/degree+i%degree+1)%n+1,attrs:Attributes{label:"E".into(),properties:vec![]}}).collect();
    let graph=Graph::in_memory(vertices,edges)?;
    let graph_us=t.elapsed().as_micros() as u64;
    let t=Instant::now();
    let reader=Reader::build(graph,Layout::Csr);
    let csr_us=t.elapsed().as_micros() as u64;
    let q="MATCH (a)-[r]->(b) WHERE a.bucket = 7 RETURN COUNT(*), SUM(ID(r))";
    let mut session=Session::new(&reader);
    session.inspection_budget(10_000_000)?;
    let count=n/1000*degree;
    let sum:u64=(7..=n).step_by(1000).map(|id|(id-1)*degree*degree+degree*(degree+1)/2).sum();
    let mut index_us=0;
    let mut runs=Vec::new();
    for indexed in [false,true] {
        if indexed {
            let t=Instant::now();
            session.index_vertex("bucket")?;
            index_us=t.elapsed().as_micros() as u64;
        }
        for workers in [1,4] {
            session.workers(workers)?;
            let reps=if indexed {31} else {7};
            let mut ns=Vec::new();
            let mut plan=String::new();
            let inspected=if indexed {count} else {n*degree};
            for i in 0..=reps {
                let t=Instant::now();
                let out=session.query(q)?;
                let elapsed=t.elapsed().as_nanos() as u64;
                assert_eq!(out.rows,vec![vec![json!(count),json!(sum)]]);
                assert_eq!(out.inspected as u64,inspected);
                if i>0 {ns.push(elapsed);}
                plan=out.plan;
            }
            let mut sorted=ns.clone();
            sorted.sort_unstable();
            let elapsed:u64=ns.iter().sum();
            runs.push(json!({"indexed":indexed,"workers":workers,"plan":plan,"inspected":inspected,
                "ns":ns,"p50_ns":sorted[reps/2],"p95_ns":sorted[(95*reps).div_ceil(100)-1],
                "queries_per_s":1e9*reps as f64/elapsed as f64}));
        }
    }
    println!("{}",json!({"vertices":n,"edges":n*degree,"graph_us":graph_us,"csr_us":csr_us,
        "index_us":index_us,"peak_rss_kib":peak_kib(),"query":q,"count":count,"sum":sum,
        "available_parallelism":std::thread::available_parallelism()?.get(),"runs":runs}));
    Ok(())
}
