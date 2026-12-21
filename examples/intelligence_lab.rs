//! EXP-006. The optional remote URL must point to the same synthetic object.
use morph_format::horizon::{self, Between, Filter, HttpSource, Options, RangeSource, Reader};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::{env, fs, io::{self, Cursor}, time::Instant};

fn measure<S:RangeSource>(reader: Reader<S>, remote: bool) -> io::Result<()> {
    let between = |field,min,max| Filter::Between(Between {field,min,max});
    let filter = Filter::And(vec![between(1,256,767),
        Filter::Or(vec![between(3,0,0),between(3,3,3)])]);
    let expected: Vec<_> = (256..768).filter(|i| matches!(i%4,0|3))
        .map(|i| vec![I64(-i),I64(i*10)]).collect();
    let mut reader = reader;
    eprintln!("metadata_bytes={}", reader.metadata_bytes());
    println!("case,sample,us,rows,requests,waves,bytes,gap_bytes,hits,misses,peak_wave_bytes,cache_bytes");
    for (name,cache_bytes,max_gap,parallelism) in [
        ("serial",0,None,1), ("parallel",0,None,4),
        ("adjacent",0,Some(0),4), ("cold",1<<20,Some(2304),4), ("warm",1<<20,Some(2304),4)
    ] {
        let mut q = reader.intelligence(Options {cache_bytes,max_gap,parallelism})?;
        for sample in 0..if remote {4} else {13} {
            if name != "warm" { q.clear_cache(); }
            let mut rows = Vec::new();
            let start = Instant::now();
            let m = q.scan(0..1024,&[4,5],Some(&filter),|t| {rows.extend(t.rows); Ok(())})?;
            let us = start.elapsed().as_micros();
            assert_eq!(rows,expected);
            assert_eq!((m.groups_pruned,m.rows),(2,256));
            if sample >= if remote {1} else {2} {
                assert_eq!(m.requests,match name {"warm"=>0,"cold"=>4,"adjacent"=>6,_=>8});
                println!("{name},{sample},{us},{},{},{},{},{},{},{},{},{}",m.rows,m.requests,
                    m.waves,m.bytes,m.gap_bytes,m.hits,m.misses,m.peak_wave_bytes,m.cache_bytes);
            }
        }
        reader = q.into_reader();
    }
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|l| l.starts_with("VmHWM:")) { eprintln!("{line}"); }
    }
    Ok(())
}

fn main() -> Result<(),Box<dyn std::error::Error>> {
    let fields:Vec<_> = (1..=5).map(|id| Field {
        id,name:format!("f{id}"),kind:Kind::I64,nullable:false,
    }).collect();
    let groups = (0..4).map(|g| Ok(Table {
        fields:fields.clone(), rows:(g*256..g*256+256).map(|i|
            vec![I64(i),I64(0),I64(i%4),I64(-i),I64(i*10)]).collect()
    }));
    let mut bytes = Vec::new();
    let seal = horizon::write(&mut bytes,&fields,groups)?;
    match env::args().nth(1).as_deref() {
        Some("remote") => {
            let src = HttpSource::new(&env::var("MORPH_URL")?,bytes.len() as u64,&env::var("MORPH_ETAG")?)?;
            measure(Reader::open(src,seal.index_id)?,true)?;
        }
        Some("fixture") => io::Write::write_all(&mut io::stdout(),&bytes)?,
        None => measure(Reader::open(Cursor::new(bytes),seal.index_id)?,false)?,
        _ => return Err("expected fixture, remote or no argument".into()),
    }
    Ok(())
}
