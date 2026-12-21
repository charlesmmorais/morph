//! Experimental typed, grouped-field container.
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::collections::HashSet;
const MAGIC: &[u8;8]=b"MORPH002";
const LIMIT: usize=16*1024*1024;
fn bad()->io::Error {io::Error::new(io::ErrorKind::InvalidData,"invalid Structure container")}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind { I64=1, F64=2, Bool=3, Utf8=4, Bytes=5 }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Field {pub id:u32,pub name:String,pub kind:Kind,pub nullable:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Value {Null,I64(i64),F64(u64),Bool(bool),Utf8(String),Bytes(Vec<u8>)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Table {pub fields:Vec<Field>,pub rows:Vec<Vec<Value>>}
fn u32out(w:&mut impl Write,n:usize)->io::Result<()> {w.write_all(&u32::try_from(n).map_err(|_|bad())?.to_le_bytes())}
fn take<const N:usize>(r:&mut impl Read)->io::Result<[u8;N]> {let mut b=[0;N];r.read_exact(&mut b)?;Ok(b)}
fn num(r:&mut impl Read)->io::Result<usize>{Ok(u32::from_le_bytes(take(r)?) as usize)}
fn blob(r:&mut impl Read,max:usize)->io::Result<Vec<u8>> {let n=num(r)?;if n>max{return Err(bad())}let mut b=vec![0;n];r.read_exact(&mut b)?;Ok(b)}
fn putblob(w:&mut impl Write,b:&[u8])->io::Result<()> {u32out(w,b.len())?;w.write_all(b)}
fn schema(fields:&[Field],rows:usize)->io::Result<()> {
 if fields.is_empty()||fields.len()>256||rows>100_000||rows.checked_mul(fields.len()).filter(|n|*n<=1_000_000).is_none(){return Err(bad())}
 let mut ids=HashSet::new();let mut names=HashSet::new();
 for f in fields {if f.id==0||f.name.is_empty()||f.name.len()>1024||!ids.insert(f.id)||!names.insert(&f.name){return Err(bad())}}
 Ok(())
}
pub(crate) fn encode(w:&mut Vec<u8>,f:&Field,v:&Value)->io::Result<()> {
 if matches!(v,Value::Null){if !f.nullable{return Err(bad())}w.push(0);return Ok(())}
 w.push(1);
 match (f.kind,v){
 (Kind::I64,Value::I64(x))=>w.extend(x.to_le_bytes()),
 (Kind::F64,Value::F64(x))=>w.extend(x.to_le_bytes()),
 (Kind::Bool,Value::Bool(x))=>w.push(*x as u8),
 (Kind::Utf8,Value::Utf8(x)) if x.len()<=LIMIT=>putblob(w,x.as_bytes())?,
 (Kind::Bytes,Value::Bytes(x)) if x.len()<=LIMIT=>putblob(w,x)?,
 _=>return Err(bad())}
 if w.len()>LIMIT{return Err(bad())}Ok(())
}
fn decode(r:&mut impl Read,f:&Field)->io::Result<Value>{decode_bounded(r,f,LIMIT)}
pub(crate) fn decode_bounded(r:&mut impl Read,f:&Field,max:usize)->io::Result<Value>{
 match take::<1>(r)?[0]{0 if f.nullable=>return Ok(Value::Null),1=>{},_=>return Err(bad())}
 Ok(match f.kind{Kind::I64=>Value::I64(i64::from_le_bytes(take(r)?)),Kind::F64=>Value::F64(u64::from_le_bytes(take(r)?)),Kind::Bool=>match take::<1>(r)?[0]{0=>Value::Bool(false),1=>Value::Bool(true),_=>return Err(bad())},Kind::Utf8=>Value::Utf8(String::from_utf8(blob(r,max)?).map_err(|_|bad())?),Kind::Bytes=>Value::Bytes(blob(r,max)?)})
}
fn partition(groups:&[Vec<usize>],n:usize)->io::Result<()>{
 let mut seen=vec![false;n];for g in groups{if g.is_empty(){return Err(bad())}for &i in g{if i>=n||seen[i]{return Err(bad())}seen[i]=true;}}
 if seen.iter().all(|x|*x){Ok(())}else{Err(bad())}
}
/// Groups contain zero-based field positions. Each group is stored row-major.
pub fn write(mut w:impl Write,t:&Table,groups:&[Vec<usize>])->io::Result<()>{
 schema(&t.fields,t.rows.len())?;partition(groups,t.fields.len())?;
 if t.rows.iter().any(|r|r.len()!=t.fields.len()){return Err(bad())}
 let mut payloads=Vec::new();let mut total=0usize;
 for g in groups{let mut p=Vec::new();for row in &t.rows{for &i in g{encode(&mut p,&t.fields[i],&row[i])?;}}
 total=total.checked_add(p.len()).filter(|n|*n<=LIMIT).ok_or_else(bad)?;payloads.push(p);}
 w.write_all(MAGIC)?;u32out(&mut w,t.rows.len())?;u32out(&mut w,t.fields.len())?;
 for f in &t.fields{w.write_all(&f.id.to_le_bytes())?;w.write_all(&[f.kind as u8,f.nullable as u8])?;putblob(&mut w,f.name.as_bytes())?;}
 u32out(&mut w,groups.len())?;
 for (g,p) in groups.iter().zip(&payloads){u32out(&mut w,g.len())?;for &i in g{u32out(&mut w,i)?;}u32out(&mut w,p.len())?;}
 for p in payloads{w.write_all(&p)?;}Ok(())
}
/// Project fields in schema order; skipped groups are not read or validated.
pub fn project(r:impl Read+Seek,ids:&[u32])->io::Result<Table>{
 Ok(project_with_layout(r,ids)?.0)
}
pub(crate) fn project_with_layout(mut r:impl Read+Seek,ids:&[u32])->io::Result<(Table,Vec<Vec<usize>>)>{

 if &take::<8>(&mut r)?!=MAGIC{return Err(bad())}
 let rows=num(&mut r)?;let n=num(&mut r)?;if n==0||n>256{return Err(bad())}
 let mut fields=Vec::new();
 for _ in 0..n{let id=u32::from_le_bytes(take(&mut r)?);let k=take::<2>(&mut r)?;let kind=match k[0]{1=>Kind::I64,2=>Kind::F64,3=>Kind::Bool,4=>Kind::Utf8,5=>Kind::Bytes,_=>return Err(bad())};if k[1]>1{return Err(bad())}let name=String::from_utf8(blob(&mut r,1024)?).map_err(|_|bad())?;fields.push(Field{id,name,kind,nullable:k[1]==1});}
 schema(&fields,rows)?;
 let ng=num(&mut r)?;if ng==0||ng>n{return Err(bad())}let mut groups=Vec::new();let mut sizes=Vec::new();let mut total=0usize;
 for _ in 0..ng{let m=num(&mut r)?;if m==0||m>n{return Err(bad())}let mut g=Vec::new();for _ in 0..m{g.push(num(&mut r)?);}let size=num(&mut r)?;total=total.checked_add(size).filter(|x|*x<=LIMIT).ok_or_else(bad)?;groups.push(g);sizes.push(size);}
 partition(&groups,n)?;
 let start=r.stream_position()?;if r.seek(SeekFrom::End(0))?!=start.checked_add(total as u64).ok_or_else(bad)?{return Err(bad())}r.seek(SeekFrom::Start(start))?;
 let selected:Vec<usize>=(0..n).filter(|&i|ids.is_empty()||ids.contains(&fields[i].id)).collect();
 if !ids.is_empty()&&(selected.len()!=ids.len()){return Err(bad())}
 let mut out=Table{fields:selected.iter().map(|&i|fields[i].clone()).collect(),rows:vec![vec![Value::Null;selected.len()];rows]};
 for (g,size) in groups.iter().zip(sizes){if !g.iter().any(|i|selected.contains(i)){r.seek(SeekFrom::Current(size as i64))?;continue}
 let mut p=vec![0;size];r.read_exact(&mut p)?;let mut c=io::Cursor::new(p);
 for row in &mut out.rows{for &i in g{let v=decode(&mut c,&fields[i])?;if let Some(j)=selected.iter().position(|x|*x==i){row[j]=v;}}}
 if c.position()!=size as u64{return Err(bad())}}
 Ok((out,groups))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn layouts_and_projection(){
 let t=Table{fields:vec![Field{id:1,name:"id".into(),kind:Kind::I64,nullable:false},Field{id:2,name:"name".into(),kind:Kind::Utf8,nullable:true},Field{id:3,name:"ok".into(),kind:Kind::Bool,nullable:false}],rows:vec![vec![Value::I64(1),Value::Utf8("Olá".into()),Value::Bool(true)],vec![Value::I64(2),Value::Null,Value::Bool(false)]]};
 for g in [vec![vec![0,1,2]],vec![vec![0],vec![1],vec![2]],vec![vec![0,2],vec![1]]]{let mut b=vec![];write(&mut b,&t,&g).unwrap();assert_eq!(project(io::Cursor::new(&b),&[]).unwrap(),t);assert_eq!(project(io::Cursor::new(&b),&[2]).unwrap().rows,vec![vec![Value::Utf8("Olá".into())],vec![Value::Null]]);for i in 0..b.len(){assert!(project(io::Cursor::new(&b[..i]),&[]).is_err());}}
 assert!(write(Vec::new(),&t,&[vec![0,0,1,2]]).is_err());
 }
}
