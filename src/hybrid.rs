//! Experimental hybrid envelope. Groups must partition fields in schema order.
use std::io::{self,Read,Write,Seek,SeekFrom,Cursor};
use crate::{structure::{self,Table},semantic};
const LIMIT:usize=17*1024*1024;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"invalid hybrid envelope")}
fn put(w:&mut impl Write,n:usize)->io::Result<()>{w.write_all(&(n as u32).to_le_bytes())}
fn num(r:&mut impl Read)->io::Result<usize>{let mut b=[0;4];r.read_exact(&mut b)?;Ok(u32::from_le_bytes(b) as usize)}
pub fn write(mut w:impl Write,t:&Table,groups:&[Vec<usize>])->io::Result<()>{
 let mut check=Vec::new();structure::write(&mut check,t,groups)?;
 if groups.iter().flatten().copied().ne(0..t.fields.len()){return Err(bad())}
 let mut parts=Vec::new();let mut total=0usize;let mut decoded=0usize;
 for g in groups{
 let sub=Table{fields:g.iter().map(|&i|t.fields[i].clone()).collect(),rows:t.rows.iter().map(|r|g.iter().map(|&i|r[i].clone()).collect()).collect()};
 let mut raw=Vec::new();structure::write(&mut raw,&sub,&[(0..g.len()).collect()])?;
 decoded=decoded.checked_add(raw.len()).filter(|n|*n<=LIMIT).ok_or_else(bad)?;
 let z=zstd::bulk::compress(&raw,3)?;let mut s=Vec::new();semantic::write(&mut s,&sub)?;
 let mut c=0u8;let mut p=raw.clone();for (id,b) in [(1,z),(2,s)]{if b.len()<p.len(){c=id;p=b;}}
 total=total.checked_add(p.len()).filter(|n|*n<=LIMIT).ok_or_else(bad)?;
 parts.push((sub.fields.iter().map(|f|f.id).collect::<Vec<_>>(),c,raw.len(),p));
 }
 w.write_all(b"MORPH006")?;put(&mut w,t.rows.len())?;put(&mut w,parts.len())?;
 for (ids,c,n,p) in &parts{put(&mut w,ids.len())?;for id in ids{w.write_all(&id.to_le_bytes())?;}w.write_all(&[*c])?;put(&mut w,*n)?;put(&mut w,p.len())?;}
 for (_,_,_,p) in parts{w.write_all(&p)?;}Ok(())
}
pub fn project(mut r:impl Read+Seek,ids:&[u32])->io::Result<Table>{
 let mut m=[0;8];r.read_exact(&mut m)?;if &m!=b"MORPH006"{return Err(bad())}
 let rows=num(&mut r)?;let groups=num(&mut r)?;if rows>100000||groups==0||groups>256{return Err(bad())}
 let mut entries=Vec::new();let mut seen=std::collections::HashSet::new();let mut total=0usize;let mut decoded=0usize;
 for _ in 0..groups{let n=num(&mut r)?;if n==0||n>256{return Err(bad())}let mut fields=Vec::new();for _ in 0..n{let id=num(&mut r)? as u32;if id==0||!seen.insert(id)||seen.len()>256{return Err(bad())}fields.push(id);}
 let mut c=[0];r.read_exact(&mut c)?;let raw=num(&mut r)?;let size=num(&mut r)?;if c[0]>2||raw==0||size==0||size>raw||(c[0]==0&&size!=raw){return Err(bad())}
 total=total.checked_add(size).filter(|n|*n<=LIMIT).ok_or_else(bad)?;decoded=decoded.checked_add(raw).filter(|n|*n<=LIMIT).ok_or_else(bad)?;entries.push((fields,c[0],raw,size));}
 if rows*seen.len()>1000000||ids.iter().any(|id|!seen.contains(id))||ids.iter().collect::<std::collections::HashSet<_>>().len()!=ids.len(){return Err(bad())}
 let start=r.stream_position()?;if r.seek(SeekFrom::End(0))?!=start.checked_add(total as u64).ok_or_else(bad)?{return Err(bad())}r.seek(SeekFrom::Start(start))?;
 let mut out=Table{fields:vec![],rows:vec![vec![];rows]};
 for (fields,c,raw,size) in entries{if !ids.is_empty()&&!fields.iter().any(|id|ids.contains(id)){r.seek(SeekFrom::Current(size as i64))?;continue}
 let mut p=vec![0;size];r.read_exact(&mut p)?;
 let t=match c{0=>structure::project(Cursor::new(p),&[])?,1=>{let b=zstd::bulk::decompress(&p,raw)?;if b.len()!=raw{return Err(bad())}structure::project(Cursor::new(b),&[])?},2=>semantic::project(Cursor::new(p),&[])?,_=>return Err(bad())};
 if t.rows.len()!=rows||t.fields.iter().map(|f|f.id).ne(fields.iter().copied()){return Err(bad())}
 let mut check=Vec::new();structure::write(&mut check,&t,&[(0..fields.len()).collect()])?;if check.len()!=raw{return Err(bad())}
 for (i,f) in t.fields.into_iter().enumerate(){if ids.is_empty()||ids.contains(&f.id){if out.fields.iter().any(|x|x.name==f.name){return Err(bad())}out.fields.push(f);for (a,b) in out.rows.iter_mut().zip(&t.rows){a.push(b[i].clone());}}}
 }Ok(out)
}
#[cfg(test)]mod tests{use super::*;use crate::{identity,structure::{Field,Kind,Value}};#[test]fn hybrid(){let t=Table{fields:(1..=3).map(|id|Field{id,name:format!("f{id}"),kind:Kind::I64,nullable:false}).collect(),rows:vec![vec![Value::I64(1),Value::I64(2),Value::I64(3)];100]};let mut b=vec![];write(&mut b,&t,&[vec![0,1],vec![2]]).unwrap();let d=project(Cursor::new(&b),&[]).unwrap();assert_eq!(d,t);assert_eq!(identity::logical_id(&d).unwrap(),identity::logical_id(&t).unwrap());assert_eq!(project(Cursor::new(&b),&[2]).unwrap().rows[0],vec![Value::I64(2)]);assert!(project(Cursor::new(&b[..b.len()-1]),&[]).is_err());}}
