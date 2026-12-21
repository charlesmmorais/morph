//! EXP-007. Check modeled byte counts against actual projection reads.
use morph_format::{evolution::*, identity, structure::{self, Field, Kind, Table, Value}};
use std::io::{self, Cursor, Read, Seek, SeekFrom};

struct Meter<'a>(Cursor<&'a [u8]>, u128);
impl Read for Meter<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        self.1 += n as u128;
        Ok(n)
    }
}
impl Seek for Meter<'_> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> { self.0.seek(pos) }
}

fn main() -> io::Result<()> {
    let t = Table {
        fields: (1..=6).map(|id| Field {
            id, name: format!("f{id}"), kind: Kind::I64, nullable: false,
        }).collect(),
        rows: (0..1000).map(|i| (1..=6).map(|j| Value::I64(i*10+j)).collect()).collect(),
    };
    let id = identity::logical_id(&t)?;
    let mut source = Vec::new();
    structure::write(&mut source, &t, &[(0..6).collect()])?;
    println!("case,plan,file_bytes,window_bytes,accesses,cells,peak_group,rewrite,total,selected");
    for (name, queries, expected) in [
        ("full",vec![(vec![],20)],0),
        ("single",(1..=6).map(|i| (vec![i],4)).collect(),2),
        ("pairs",vec![(vec![1,2],12),(vec![3,4],6),(vec![5,6],2)],3),
        ("rare",vec![(vec![1,2],1)],0),
    ] {
        let mut trace = Trace::default();
        for (ids,n) in &queries { trace.record(ids,*n)?; }
        let outcome = evolve(&source,id,&trace,Policy::default(),0,None)?;
        assert_eq!(outcome.selected,expected);
        for (i,e) in outcome.estimates.iter().enumerate() {
            let mut bytes = Vec::new();
            structure::write(&mut bytes,&t,&e.layout)?;
            assert_eq!(bytes.len(),e.file_bytes);
            assert_eq!(identity::logical_id(&structure::project(Cursor::new(&bytes),&[])?)?,id);
            let mut read = 0;
            for (ids,n) in &queries {
                let mut meter = Meter(Cursor::new(bytes.as_slice()),0);
                let reference = structure::project(Cursor::new(&source),ids)?;
                for _ in 0..*n {
                    meter.rewind()?;
                    assert_eq!(structure::project(&mut meter,ids)?,reference);
                }
                read += meter.1;
            }
            assert_eq!(read,e.read_bytes);
            println!("{name},{:?},{},{read},{},{},{},{},{},{}",e.strategy,e.file_bytes,
                e.accesses,e.decoded_cells,e.peak_group,e.rewrite,e.total,i==outcome.selected);
        }
    }
    Ok(())
}
