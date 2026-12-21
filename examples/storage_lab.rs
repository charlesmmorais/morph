//! EXP-013. Generate an immutable ring, reopen, sample both directions and audit.
use morph_format::{graph::{*,storage::*},identity::hex};
use std::{env,fs,io,time::Instant};
use serde_json::json;

fn attrs(label:&str)->Attributes {Attributes{label:label.into(),properties:vec![]}}
fn rss()->Option<u64> {
    fs::read_to_string("/proc/self/status").ok()?.lines()
        .find(|s|s.starts_with("VmHWM:"))?.split_whitespace().nth(1)?.parse().ok()
}

fn main()->io::Result<()> {
    let args:Vec<_>=env::args().collect();
    let path=&args[1];
    let m:u32=args[2].parse().unwrap();
    assert!([100_000,10_000_000,100_000_000].contains(&m));
    let n=100_000u64;
    let d=m as u64/n;
    let vs:Vec<_>=(1..=n).map(|id|Vertex{id,attrs:attrs("V")}).collect();
    let edges=(0..m as u64).map(|i|Edge{id:i+1,src:i/d+1,dst:(i/d+i%d+1)%n+1,attrs:attrs("E")});
    let t=Instant::now();
    let receipt=create(path,&vs,m,edges,1_000_000)?;
    let write_us=t.elapsed().as_micros() as u64;
    drop(vs);
    let t=Instant::now();
    let mut store=Store::open(path,receipt,64)?;
    let open_us=t.elapsed().as_micros() as u64;
    let id=50001u64;
    let expected_out:Vec<_>=(1..=d).map(|j|(id-1)*d+j).collect();
    let expected_in:Vec<_>=(1..=d).rev().map(|j|(id-j-1)*d+j).collect();
    let mut times=vec![];
    let mut bytes=vec![];
    for _ in 0..6 {
        let before=store.stats();
        let start=Instant::now();
        let mut out=vec![];
        let mut inc=vec![];
        store.visit(id,Direction::Out,|e|{out.push(e.id);true})?;
        store.visit(id,Direction::In,|e|{inc.push(e.id);true})?;
        times.push(start.elapsed().as_nanos() as u64);
        bytes.push(store.stats().bytes-before.bytes);
        assert_eq!(out,expected_out);
        assert_eq!(inc,expected_in);
    }
    let stats=store.stats();
    assert_eq!(store.vertex(id)?.unwrap().id,id);
    assert_eq!(store.edge(m as u64)?.unwrap().dst,d);
    assert!(store.cached_pages()<=64);
    let t=Instant::now();
    store.audit()?;
    let audit_us=t.elapsed().as_micros() as u64;
    let base_rss=rss();
    drop(store);
    // Repeat the exact same workload with enough room for the inbound working set.
    let mut larger=Store::open(path,receipt,1024)?;
    let mut large_ns=vec![];
    let mut large_bytes=vec![];
    for _ in 0..6 {
        let before=larger.stats();
        let start=Instant::now();
        let mut out=vec![];
        let mut inc=vec![];
        larger.visit(id,Direction::Out,|e|{out.push(e.id);true})?;
        larger.visit(id,Direction::In,|e|{inc.push(e.id);true})?;
        large_ns.push(start.elapsed().as_nanos() as u64);
        large_bytes.push(larger.stats().bytes-before.bytes);
        assert_eq!(out,expected_out);
        assert_eq!(inc,expected_in);
    }
    assert!(large_bytes[1..].iter().all(|&n|n==0));
    let large=json!({"cache_pages":1024,"pair_ns":large_ns,"pair_page_bytes":large_bytes,
        "resident_pages":larger.cached_pages(),"process_peak_rss_kib":rss()});
    println!("{}",json!({"larger":large,"experiment":"EXP-013","vertices":n,"edges":m,"vertex":id,
        "mlid":hex(&receipt.mlid),"root":hex(&receipt.root),"file_bytes":fs::metadata(path)?.len(),
        "write_us":write_us,"open_us":open_us,"audit_us":audit_us,"peak_rss_kib":base_rss,
        "page_bytes":PAGE,"cache_pages":64,"pair_ns":times,"pair_page_bytes":bytes,
        "page_hits":stats.hits,"page_misses":stats.misses,"degree":d,
        "out_sum":expected_out.iter().sum::<u64>(),"in_sum":expected_in.iter().sum::<u64>()}));
    Ok(())
}
