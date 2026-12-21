use morph_format::horizon::{self, Between, Filter, HttpSource, Options, RangeSource, Reader};
use morph_format::structure::{Field, Kind, Table, Value::{self, I64, Null}};
use std::io::{self, Cursor, Read, Write};
use std::net::TcpListener;
use std::time::Duration;

fn cond(field:u32,min:i64,max:i64) -> Filter {
    Filter::Between(Between {field,min,max})
}

fn data() -> (Vec<u8>, horizon::Seal) {
    let fields: Vec<_> = (1..=5).map(|id| Field {
        id, name: format!("f{id}"), kind:Kind::I64, nullable:true,
    }).collect();
    let groups = (0..3).map(|g| Ok(Table {
        fields:fields.clone(),
        rows:(g*4..g*4+4).map(|i| vec![
            I64(i), if i < 4 {Null} else {I64(i%2)}, I64(i*10), I64(-i), I64(50)
        ]).collect(),
    }));
    let mut bytes = vec![];
    let seal = horizon::write(&mut bytes,&fields,groups).unwrap();
    (bytes,seal)
}

#[test]
fn nested_filters_reuse_and_prune() -> io::Result<()> {
    let (bytes,s) = data();
    let mut q = Reader::open(Cursor::new(bytes),s.index_id)?.intelligence(Options::default())?;
    let expr = Filter::Or(vec![
        Filter::And(vec![cond(1,4,7),cond(2,1,1)]),cond(3,20,20)
    ]);
    for warm in [false,true] {
        let mut rows = vec![];
        let m = q.scan(1..11,&[3,1],Some(&expr),|t| { rows.extend(t.rows); Ok(()) })?;
        assert_eq!(rows,[[I64(2),I64(20)],[I64(5),I64(50)],[I64(7),I64(70)]]);
        assert_eq!((m.groups_examined,m.groups_pruned,m.rows),(3,1,3));
        assert_eq!(m.selectivity(),Some(0.3));
        assert_eq!((m.hits,m.misses,m.requests),if warm {(5,0,0)} else {(0,5,4)});
        assert_eq!(m.bytes,if warm {0} else {180});
    }
    q.clear_cache();
    let m = q.scan(0..4,&[],Some(&cond(2,0,1)),|_| panic!())?;
    assert_eq!((m.requests,m.groups_pruned),(0,1));
    assert_eq!(q.scan(0..0,&[],None,|_| panic!())?.selectivity(),None);
    Ok(())
}

#[test]
fn choices_preserve_order_and_match_scalar_oracle() -> io::Result<()> {
    let (bytes,s) = data();
    for gap in [None,Some(0),Some(128)] {
        let mut q = Reader::open(Cursor::new(&bytes),s.index_id)?.intelligence(Options {
            max_gap:gap,cache_bytes:80,parallelism:2
        })?;
        for start in 0..12 {
            let expr = Filter::And(vec![cond(1,1,10), Filter::Or(vec![
                cond(1,2,2),cond(2,1,1),cond(3,80,80)
            ])]);
            let mut got = vec![];
            let m = q.scan(start..12,&[5,1],Some(&expr),|b| {got.extend(b.rows); Ok(())})?;
            let expected:Vec<Vec<Value>> = (start as i64..12)
                .filter(|&i| (1..=10).contains(&i) && (i==2 || (i>=4 && i%2==1) || i==8))
                .map(|i| vec![I64(i),I64(50)]).collect();
            assert_eq!(got,expected);
            assert!(m.cache_bytes <= 80);
        }
    }
    Ok(())
}

#[test]
fn gaps_and_eviction_are_accounted_for() -> io::Result<()> {
    assert_eq!(Options::default().parallelism,1);
    let (bytes,s) = data();
    let mut q = Reader::open(Cursor::new(bytes),s.index_id)?.intelligence(Options {
        max_gap:Some(36),cache_bytes:72,parallelism:2
    })?;
    let m = q.scan(4..8,&[1,3,5],None,|_| Ok(()))?;
    assert_eq!((m.requests,m.bytes,m.gap_bytes,m.evictions),(1,180,72,1));
    let m = q.scan(4..8,&[3],None,|_| Ok(()))?;
    assert_eq!(m.hits,1);
    assert_eq!(q.scan(4..8,&[2],None,|_| Ok(()))?.misses,1);
    assert_eq!(q.scan(4..8,&[3],None,|_| Ok(()))?.hits,1);
    assert_eq!(q.scan(4..8,&[5],None,|_| Ok(()))?.misses,1);
    Ok(())
}

#[test]
fn invalid_filters_and_untrusted_pages() -> io::Result<()> {
    let (mut bytes,s) = data();
    bytes[8] ^= 1;
    let mut q = Reader::open(Cursor::new(bytes),s.index_id)?.intelligence(Options::default())?;
    let mut deep = cond(1,0,1);
    for _ in 0..16 {deep = Filter::Or(vec![deep]);}
    for bad in [cond(99,1,2),cond(1,5,2),Filter::And(vec![]),Filter::Or(vec![]),deep,
                Filter::And(vec![cond(1,0,1);128])] {
        assert!(q.scan(0..1,&[],Some(&bad),|_| panic!()).is_err());
    }
    assert!(q.scan(0..13,&[],None,|_| panic!()).is_err());
    assert!(q.scan(0..1,&[2,2],None,|_| panic!()).is_err());
    for _ in 0..2 {assert!(q.scan(0..1,&[1,2],None,|_| panic!()).is_err());}
    assert!(q.into_reader().intelligence(Options { parallelism:9,..Options::default() }).is_err());
    Ok(())
}

#[test]
fn http_two_requests_in_flight_before_first_response() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let mut source = HttpSource::new(&format!("http://{}/data",listener.local_addr()?),9,"\"r\"")?;
    let worker = std::thread::spawn(move || -> io::Result<()> {
        let mut sockets = vec![];
        for _ in 0..2 {
            let (mut socket,_) = listener.accept()?;
            socket.set_read_timeout(Some(Duration::from_secs(5)))?;
            let mut buf = vec![];
            while !buf.ends_with(b"\r\n\r\n") && buf.len()<8192 {
                let mut b=[0]; socket.read_exact(&mut b)?; buf.push(b[0]);
            }
            let text = String::from_utf8(buf).unwrap().to_ascii_lowercase();
            assert!(text.contains("if-match: \"r\""));
            let (range,value) = if text.contains("range: bytes=0-2") {("0-2","abc")}
                else {assert!(text.contains("range: bytes=6-8")); ("6-8","ghi")};
            sockets.push((socket,range,value));
        }
        for (mut socket,range,value) in sockets.into_iter().rev() {
            write!(socket,"HTTP/1.1 206 Partial Content\r\nETag: \"r\"\r\nContent-Range: bytes {range}/9\r\nContent-Length: 3\r\nConnection: close\r\n\r\n{value}")?;
        }
        Ok(())
    });
    let mut requests = [(0,vec![0;3]),(6,vec![0;3])];
    source.read_many(&mut requests)?;
    worker.join().unwrap()?;
    assert_eq!(requests[0].1,b"abc");
    assert_eq!(requests[1].1,b"ghi");
    Ok(())
}
