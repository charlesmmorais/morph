//! Bounded lossless compression envelope for MORPH002.
use std::io::{self,Read,Write,Cursor};
use crate::structure::{self,Table};
const LIMIT:usize=17*1024*1024;
const BLOCK:usize=65536;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"invalid Density envelope")}
fn num(r:&mut impl Read)->io::Result<usize>{let mut b=[0;4];r.read_exact(&mut b)?;Ok(u32::from_le_bytes(b) as usize)}
fn put(w:&mut impl Write,n:usize)->io::Result<()>{w.write_all(&(n as u32).to_le_bytes())}
fn rle(b:&[u8])->Vec<u8>{let mut out=Vec::new();let mut i=0;while i<b.len(){let mut n=1;while n<255&&i+n<b.len()&&b[i+n]==b[i]{n+=1}out.extend([n as u8,b[i]]);i+=n;}out}
fn unrle(b:&[u8],n:usize)->io::Result<Vec<u8>>{if b.len()%2!=0{return Err(bad())}let mut out=Vec::with_capacity(n);for p in b.chunks_exact(2){let k=p[0] as usize;if k==0||out.len()+k>n{return Err(bad())}out.resize(out.len()+k,p[1]);}if out.len()!=n{return Err(bad())}Ok(out)}
/// Compress independent fixed-size byte blocks; choose smallest payload, raw on ties.
pub fn write(mut w:impl Write,t:&Table,groups:&[Vec<usize>])->io::Result<()>{
 let mut raw=Vec::new();structure::write(&mut raw,t,groups)?;if raw.len()>LIMIT{return Err(bad())}
 w.write_all(b"MORPH003")?;put(&mut w,raw.len())?;
 for b in raw.chunks(BLOCK){let compressed=rle(b);let (codec,p)=if compressed.len()<b.len(){(1,&compressed[..])}else{(0,b)};w.write_all(&[codec])?;put(&mut w,p.len())?;w.write_all(p)?;}
 Ok(())
}
/// Decode bounded blocks, then validate the complete inner Structure file.
pub fn read(mut r:impl Read)->io::Result<Table>{
 let mut magic=[0;8];r.read_exact(&mut magic)?;if &magic!=b"MORPH003"{return Err(bad())}
 let total=num(&mut r)?;if total==0||total>LIMIT{return Err(bad())}
 let mut raw=Vec::with_capacity(total);
 while raw.len()<total{let n=(total-raw.len()).min(BLOCK);let mut c=[0];r.read_exact(&mut c)?;let size=num(&mut r)?;if size==0||size>n{return Err(bad())}let mut p=vec![0;size];r.read_exact(&mut p)?;match c[0]{0 if size==n=>raw.extend(p),1=>raw.extend(unrle(&p,n)?),_=>return Err(bad())}}
 if r.read(&mut [0;1])?!=0{return Err(bad())}structure::project(Cursor::new(raw),&[])
}
#[cfg(test)]mod tests{use super::*;use crate::{identity,structure::{Field,Kind,Value}};
#[test]fn roundtrip(){let t=Table{fields:vec![Field{id:1,name:"x".into(),kind:Kind::I64,nullable:false}],rows:vec![vec![Value::I64(0)];10000]};let mut b=Vec::new();write(&mut b,&t,&[vec![0]]).unwrap();let d=read(&b[..]).unwrap();assert_eq!(d,t);assert_eq!(identity::logical_id(&d).unwrap(),identity::logical_id(&t).unwrap());assert!(b.len()<90000);for i in [0,8,12,b.len()-1]{assert!(read(&b[..i]).is_err())}b.push(0);assert!(read(&b[..]).is_err());}
#[test]fn malformed(){assert!(unrle(&[0,1],1).is_err());assert!(unrle(&[255,1],2).is_err());assert!(unrle(&[1],1).is_err());assert!(unrle(&[1,1],2).is_err());}
}
