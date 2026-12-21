//! Deterministic in-memory morphology benchmark. CSV on stdout.
use morph_format::{structure::{self,Table,Field,Kind,Value},identity};
use std::{io::{self,Cursor,Read,Seek,SeekFrom},time::Instant,hint::black_box};
struct Meter<'a>{inner:Cursor<&'a [u8]>,read:u64}
impl Read for Meter<'_>{fn read(&mut self,b:&mut [u8])->io::Result<usize>{let n=self.inner.read(b)?;self.read+=n as u64;Ok(n)}}
impl Seek for Meter<'_>{fn seek(&mut self,p:SeekFrom)->io::Result<u64>{self.inner.seek(p)}}
fn main()->io::Result<()>{
 let n:usize=std::env::args().nth(1).unwrap_or("10000".into()).parse().expect("row count");
 assert!((1..=100000).contains(&n));
 let t=Table{fields:(0..8).map(|i|Field{id:i+1,name:format!("f{i}"),kind:Kind::I64,nullable:false}).collect(),rows:(0..n).map(|r|(0..8).map(|c|Value::I64(((r*31+c*17)%1009) as i64)).collect()).collect()};
 let expected=identity::logical_id(&t)?;
 let layouts=[("row",vec![(0..8).collect()]),("column",(0..8).map(|i|vec![i]).collect()),("hybrid",vec![vec![0,1],vec![2,3,4],vec![5,6,7]])];
 let mut files=Vec::new();
 for (name,g) in &layouts{let mut b=Vec::new();structure::write(&mut b,&t,g)?;assert_eq!(identity::logical_id(&structure::project(Cursor::new(&b),&[])?)?,expected);files.push((*name,b));}
 println!("rows,layout,operation,rep,file_bytes,read_bytes,elapsed_ns");
 for rep in 0..12{for k in 0..3{let (name,b)=&files[(k+rep)%3];for (op,ids) in [("full",&[][..]),("narrow",&[1][..]),("pair",&[1,2][..])]{let mut m=Meter{inner:Cursor::new(b.as_slice()),read:0};let start=Instant::now();let out=structure::project(&mut m,ids)?;let ns=start.elapsed().as_nanos();black_box(out);if rep>=2{println!("{n},{name},{op},{},{},{},{ns}",rep-2,b.len(),m.read);}}
 for (target,g) in &layouts{if target==name{continue}let mut m=Meter{inner:Cursor::new(b.as_slice()),read:0};let start=Instant::now();let decoded=structure::project(&mut m,&[])?;let mut dest=Vec::new();structure::write(&mut dest,&decoded,g)?;let ns=start.elapsed().as_nanos();black_box(dest);if rep>=2{println!("{n},{name},convert_{target},{},{},{},{ns}",rep-2,b.len(),m.read);}}
 }}
 Ok(())
}
