use morph_format::horizon::{self, Between, HttpSource, RangeSource, Reader, Seal};
use morph_format::structure::{Field, Kind, Table, Value::*};
use std::io::{self, Cursor, Read, Write};
use std::net::TcpListener;
use std::time::Duration;
use sha2::{Digest,Sha256};

#[path="../examples/horizon_lab.rs"]
mod lab;

#[test]
fn actual_file_bytes_match_exp005() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("morph-horizon-{}-{}",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let result = lab::measure(&path);
    if result.is_ok() { std::fs::remove_file(&path)?; }
    assert_eq!(result?,include_str!("../results/EXP-005/reads.csv").replace("\r\n","\n"));
    Ok(())
}

fn batches() -> Vec<Table> {
    let fields: Vec<Field> = [Kind::I64,Kind::Utf8,Kind::Bool,Kind::F64,Kind::Bytes]
        .into_iter().enumerate().map(|(i,kind)| Field {
            id:(i+1) as u32,name:format!("f{i}"),kind,nullable:true
        }).collect();
    vec![
        Table { fields:fields.clone(), rows:vec![
            vec![I64(i64::MIN),Utf8("Olá".into()),Bool(true),F64(1<<63),Bytes(vec![1])],
            vec![I64(5),Utf8("B".into()),Null,F64(0x7ff8000000001234),Bytes(vec![])]] },
        Table { fields:fields.clone(),rows:vec![vec![Null;5]] },
        Table { fields,rows:vec![vec![I64(i64::MAX),Null,Bool(false),Null,Null]] },
    ]
}

fn sample() -> (Vec<u8>,Seal) {
    let mut bytes = vec![];
    let seal = horizon::write(&mut bytes,&batches()[0].fields,batches().into_iter().map(Ok)).unwrap();
    (bytes,seal)
}

#[test]
fn lazy_projection_filter_and_boundary_cases() -> io::Result<()> {
    let (bytes,s) = sample();
    let mut r = Reader::open(Cursor::new(bytes),s.index_id)?;
    assert_eq!(r.rows(),4);
    let mut actual = vec![];
    r.scan(0..4,&[],None,|t| {actual.push(t);Ok(())})?;
    assert_eq!(actual,batches());
    let pred = |min,max| Some(Between { field:1,min,max });
    let scan = r.scan(1..4,&[2,1],pred(5,5),|t| {
        assert_eq!(t.rows,vec![vec![I64(5),Utf8("B".into())]]);
        Ok(())
    })?;
    assert_eq!((scan.pages,scan.rows,scan.groups_skipped),(2,1,2));
    let miss = r.scan(0..4,&[2],pred(3,4),|_| panic!())?;
    assert_eq!((miss.pages,miss.rows),(1,0));
    assert_eq!(r.scan(3..3,&[],None,|_| panic!())?.pages,0);
    assert!(r.scan(0..5,&[],None,|_| panic!()).is_err());
    assert!(r.scan(0..4,&[1,1],None,|_| panic!()).is_err());
    assert!(r.scan(0..4,&[99],None,|_| panic!()).is_err());
    assert!(r.scan(0..4,&[],pred(5,1),|_| panic!()).is_err());
    assert!(r.scan(0..4,&[],Some(Between {field:2,min:0,max:1}),|_| panic!()).is_err());
    assert!(r.scan(0..4,&[],None,|_| Err(io::Error::other("stop"))).is_err());
    Ok(())
}

#[test]
fn skipped_damage_is_detected_on_access() -> io::Result<()> {
    let (mut bytes,s) = sample();
    bytes[8] ^= 1;
    let mut r = Reader::open(Cursor::new(bytes),s.index_id)?;
    assert_eq!(r.scan(0..2,&[2],None,|_| Ok(()))?.pages,1);
    assert!(r.scan(0..2,&[1],None,|_| panic!()).is_err());
    Ok(())
}

#[test]
fn invalid_envelopes_offsets_and_limits() -> io::Result<()> {
    let (bytes,s) = sample();
    for n in 0..bytes.len() {
        assert!(Reader::open(Cursor::new(&bytes[..n]),s.index_id).is_err());
    }
    assert!(Reader::open(Cursor::new(&bytes),[0;32]).is_err());
    let end = bytes.len()-44;
    let u32at = |at| u32::from_le_bytes(bytes[at..at+4].try_into().unwrap()) as usize;
    let start = end - u32at(end);
    let first = start + 12 + u32at(start);
    for pos in [start,first,first+8,first+12] {
        let mut broken = bytes.clone();
        broken[pos] ^= 128;
        assert!(Reader::open(Cursor::new(&broken),s.index_id).is_err());
        let id: [u8;32] = Sha256::new().chain_update(b"MORPH:HORIZON:v1\0")
            .chain_update(&broken[start..end]).finalize().into();
        broken[end+4..end+36].copy_from_slice(&id);
        assert!(Reader::open(Cursor::new(broken),id).is_err());
    }
    let mut t = batches().remove(0);
    let mut empty = vec![];
    let seal = horizon::write(&mut empty,&t.fields,[])?;
    assert_eq!(Reader::open(Cursor::new(empty),seal.index_id)?.rows(),0);
    let fields = t.fields.clone();
    t.rows[0][4] = Bytes(vec![1;4*1024*1024]);
    assert!(horizon::write(&mut vec![],&fields,[Ok(t)]).is_err());
    Ok(())
}

#[test]
fn http_ranges_pin_version_and_reject_inconsistent_replies() -> io::Result<()> {
    assert!(HttpSource::new("https://example.invalid",10,"W/\"old\"").is_err());
    for (status,range,etag,payload,ok) in [
        (206,"bytes 2-4/10","v1","abc",true),
        (200,"bytes 2-4/10","v1","abc",false),
        (206,"bytes 2-4/10","v2","abc",false),
        (206,"bytes 2-4/11","v1","abc",false),
        (206,"bytes 3-5/10","v1","abc",false),
        (206,"bytes 2-4/10","v1","ab",false),
        (412,"bytes 2-4/10","v1","abc",false),
    ] {
        let server = TcpListener::bind("127.0.0.1:0")?;
        let mut client = HttpSource::new(&format!("http://{}/data",server.local_addr()?),10,"\"v1\"")?;
        let worker = std::thread::spawn(move || -> io::Result<()> {
            let (mut stream,_) = server.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            let mut buf = Vec::new();
            while !buf.ends_with(b"\r\n\r\n") && buf.len()<8192 {
                let mut b=[0];
                stream.read_exact(&mut b)?;
                buf.push(b[0]);
            }
            let headers = String::from_utf8(buf).unwrap().to_ascii_lowercase();
            assert!(headers.contains("range: bytes=2-4\r\n"));
            assert!(headers.contains("if-match: \"v1\"\r\n"));
            let response = format!("HTTP/1.1 {status} Test\r\nETag: \"{etag}\"\r\nContent-Range: {range}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",payload.len());
            stream.write_all(response.as_bytes())
        });
        let mut dst = [0;3];
        assert_eq!(client.read_at(2,&mut dst).is_ok(),ok);
        if ok { assert_eq!(&dst,b"abc"); }
        worker.join().unwrap()?;
    }
    Ok(())
}

#[test]
fn independent_column_vector() -> io::Result<()> {
    let hex = include_str!("horizon.hex").trim();
    let data: Vec<u8> = (0..hex.len()).step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let fields = vec![
        Field { id:1, name:"id".into(), kind:Kind::I64, nullable:true },
        Field { id:2, name:"name".into(), kind:Kind::Utf8, nullable:true },
    ];
    let tables = vec![
        Table { fields:fields.clone(),rows:vec![vec![I64(-7),Utf8("Olá".into())],vec![Null,Null]] },
        Table { fields:fields.clone(),rows:vec![vec![Null,Utf8(String::new())]] },
    ];
    let mut bytes = Vec::new();
    let seal = horizon::write(&mut bytes,&fields,tables.clone().into_iter().map(Ok))?;
    assert_eq!(bytes,data);
    let mut r = Reader::open(Cursor::new(data),seal.index_id)?;
    let mut out = Vec::new();
    r.scan(0..3,&[],None,|t| {out.push(t);Ok(())})?;
    assert_eq!(out,tables);
    let mut window = vec![];
    r.scan(1..3,&[2],None,|t| {window.extend(t.rows);Ok(())})?;
    assert_eq!(window,vec![vec![Null],vec![Utf8(String::new())]]);
    Ok(())
}

#[test]
fn end_to_end_http_scan_uses_only_requested_pages() -> io::Result<()> {
    let (data,s) = sample();
    let server = TcpListener::bind("127.0.0.1:0")?;
    let source = HttpSource::new(&format!("http://{}/data",server.local_addr()?),s.bytes,"\"rev\"")?;
    let worker = std::thread::spawn(move || -> io::Result<Vec<(usize,usize)>> {
        let mut requests = vec![];
        for _ in 0..5 {
            let (mut socket,_) = server.accept()?;
            socket.set_read_timeout(Some(Duration::from_secs(5)))?;
            let mut headers = Vec::new();
            while !headers.ends_with(b"\r\n\r\n") && headers.len()<8192 {
                let mut b = [0];
                socket.read_exact(&mut b)?;
                headers.push(b[0]);
            }
            let raw = String::from_utf8(headers).unwrap().to_ascii_lowercase();
            assert!(raw.contains("if-match: \"rev\""));
            let (from,to) = raw.lines().find_map(|l| l.strip_prefix("range: bytes="))
                .unwrap().split_once('-').unwrap();
            let (a,b) = (from.parse::<usize>().unwrap(),to.parse::<usize>().unwrap());
            requests.push((a,b));
            write!(socket,"HTTP/1.1 206 Partial Content\r\nETag: \"rev\"\r\nContent-Length: {}\r\nContent-Range: bytes {a}-{b}/{}\r\nConnection: close\r\n\r\n",b-a+1,data.len())?;
            socket.write_all(&data[a..=b])?;
        }
        Ok(requests)
    });
    let mut reader = Reader::open(source,s.index_id)?;
    let report = reader.scan(0..4,&[2],Some(Between {field:1,min:5,max:5}),|batch| {
        assert_eq!(batch.rows,vec![vec![Utf8("B".into())]]);
        Ok(())
    })?;
    assert_eq!((report.pages,report.rows),(2,1));
    let ranges = worker.join().unwrap()?;
    assert_eq!(ranges[0],(0,7));
    assert_eq!(&ranges[3..],&[(8,25),(26,40)]);
    Ok(())
}
