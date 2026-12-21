//! EXP-005. Measure actual application bytes returned by an unbuffered File.
use morph_format::horizon::{self, Between, Reader};
use morph_format::structure::{Field, Kind, Table, Value::{Bytes, I64}};
use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom};
use std::path::Path;

struct Meter {
    file: File,
    bytes: u64,
    calls: usize,
}

impl Read for Meter {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(dst)?;
        self.bytes += n as u64;
        self.calls += 1;
        Ok(n)
    }
}

impl Seek for Meter {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> { self.file.seek(pos) }
}

pub fn measure(path: &Path) -> io::Result<String> {
    let fields: Vec<_> = ["id","amount","score","payload"].iter().enumerate().map(|(i,name)|
        Field { id: i as u32+1, name: name.to_string(), nullable:false,
                kind: if i == 3 { Kind::Bytes } else { Kind::I64 } }).collect();
    let batches = (0..100).map(|g| Ok(Table {
        fields: fields.clone(),
        rows: (g*1000..g*1000+1000).map(|i| vec![
            I64(i), I64(3*i), I64(i%100), Bytes(vec![i as u8;720])
        ]).collect(),
    }));
    let mut out = BufWriter::new(File::create_new(path)?);
    let seal = horizon::write(&mut out,&fields,batches)?;
    drop(out);
    assert_eq!(std::fs::metadata(path)?.len(),seal.bytes);
    let mut csv = String::from("query,file_bytes,metadata_bytes,page_bytes,total_bytes,pages,rows\n");
    let filter = Between { field:1, min:42010, max:42019 };
    for (name,range,ids,pred,first,count) in [
        ("full",0..100000,vec![],None,0,100000),
        ("amount",0..100000,vec![2],None,0,100000),
        ("id_filter",0..100000,vec![2],Some(filter),42010,10),
        ("row_window",42010..42020,vec![2],None,42010,10),
        ("outside",0..100000,vec![2],Some(Between{field:1,min:-2,max:-1}),0,0),
    ] {
        let mut reader = Reader::open(Meter { file:File::open(path)?,bytes:0,calls:0 },seal.index_id)?;
        let mut seen = 0;
        let report = reader.scan(range,&ids,pred,|batch| {
            for row in batch.rows {
                let i = first + seen;
                if ids.is_empty() {
                    assert_eq!(row,[I64(i),I64(i*3),I64(i%100),Bytes(vec![i as u8;720])]);
                } else {
                    assert_eq!(row,[I64(i*3)]);
                }
                seen += 1;
            }
            Ok(())
        })?;
        assert_eq!(seen,count);
        assert_eq!(report.rows,seen as u64);
        let meta = reader.metadata_bytes();
        let meter = reader.into_source();
        assert_eq!(meta + report.bytes,meter.bytes);
        assert!(meter.calls >= 3 + report.pages);
        csv.push_str(&format!("{name},{},{meta},{},{},{},{}\n",
            seal.bytes,report.bytes,meter.bytes,report.pages,report.rows));
    }
    Ok(csv)
}

#[allow(dead_code)]
fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("provide a new file path");
    print!("{}",measure(Path::new(&path))?);
    Ok(())
}
