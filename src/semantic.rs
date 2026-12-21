//! Field-group compression with independently addressable payloads.
use std::io::{self,Read,Write,Seek,SeekFrom,Cursor};
use crate::{structure::{self,Table},density,codecs};
use crate::structure::{Kind,Value};
const LIMIT:usize=17*1024*1024;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"invalid semantic container")}
fn put(w:&mut impl Write,n:usize)->io::Result<()>{w.write_all(&(n as u32).to_le_bytes())}
fn num(r:&mut impl Read)->io::Result<usize>{let mut b=[0;4];r.read_exact(&mut b)?;Ok(u32::from_le_bytes(b) as usize)}
// Typed payload: empty one-field MORPH002 schema, followed by width and packed values.
fn typed(t:&Table,delta:bool)->io::Result<Option<Vec<u8>>>{
 if t.fields[0].kind!=Kind::I64{return Ok(None)}
 let mut v=Vec::new();for row in &t.rows{if let Value::I64(x)=&row[0]{v.push(*x)}else{return Ok(None)}}
 if delta{v=codecs::delta_encode(&v);}
 let u:Vec<u64>=v.iter().map(|&x|x as u64).collect();
 let width=(64-u.iter().copied().max().unwrap_or(0).leading_zeros()) as u8;
 let mut schema=Vec::new();structure::write(&mut schema,&Table{fields:t.fields.clone(),rows:vec![]},&[vec![0]])?;
 let mut out=Vec::new();put(&mut out,schema.len())?;out.extend(schema);out.push(width);out.extend(codecs::pack(&u,width)?);Ok(Some(out))
}
fn decode_typed(p:&[u8],rows:usize,delta:bool)->io::Result<Table>{
 let mut r=Cursor::new(p);let n=num(&mut r)?;if n>2048||n+5>p.len(){return Err(bad())}
 let mut t=structure::project(Cursor::new(&p[4..4+n]),&[])?;
 if t.fields.len()!=1||t.fields[0].kind!=Kind::I64||!t.rows.is_empty(){return Err(bad())}
 let mut v:Vec<i64>=codecs::unpack(&p[5+n..],rows,p[4+n])?.into_iter().map(|x|x as i64).collect();
 if delta{v=codecs::delta_decode(&v);}
 t.rows=v.into_iter().map(|x|vec![Value::I64(x)]).collect();Ok(t)
}
fn dictionary_payload(t:&Table)->io::Result<Option<Vec<u8>>>{
 if t.fields[0].kind!=Kind::Utf8{return Ok(None)}
 let mut values=Vec::new();for row in &t.rows{if let Value::Utf8(x)=&row[0]{values.push(x.clone())}else{return Ok(None)}}
 let (dict,ids)=codecs::dictionary(&values)?;
 let mut schema=Vec::new();structure::write(&mut schema,&Table{fields:t.fields.clone(),rows:vec![]},&[vec![0]])?;
 let mut out=Vec::new();put(&mut out,schema.len())?;out.extend(schema);put(&mut out,dict.len())?;
 for s in dict{put(&mut out,s.len())?;out.extend(s.as_bytes());}
 let u:Vec<u64>=ids.into_iter().map(u64::from).collect();let width=(64-u.iter().copied().max().unwrap_or(0).leading_zeros()) as u8;
 out.push(width);out.extend(codecs::pack(&u,width)?);Ok(Some(out))
}
fn decode_dictionary(p:&[u8],rows:usize)->io::Result<Table>{
 let mut r=Cursor::new(p);let n=num(&mut r)?;if n>2048||n+8>p.len(){return Err(bad())}
 let mut t=structure::project(Cursor::new(&p[4..4+n]),&[])?;
 if t.fields.len()!=1||t.fields[0].kind!=Kind::Utf8||!t.rows.is_empty(){return Err(bad())}
 r.set_position((4+n) as u64);let k=num(&mut r)?;if k>rows{return Err(bad())}
 let mut d=Vec::new();let mut seen=std::collections::HashSet::new();
 for _ in 0..k{let len=num(&mut r)?;let start=r.position() as usize;let end=start.checked_add(len).filter(|&e|e<=p.len()).ok_or_else(bad)?;
 let s=std::str::from_utf8(&p[start..end]).map_err(|_|bad())?.to_owned();if !seen.insert(s.clone()){return Err(bad())}d.push(s);r.set_position(end as u64);}
 let mut w=[0];r.read_exact(&mut w)?;if w[0]>32{return Err(bad())}
 let ids:Vec<u32>=codecs::unpack(&p[r.position() as usize..],rows,w[0])?.into_iter().map(|x|x as u32).collect();
 t.rows=codecs::undictionary(&d,&ids)?.into_iter().map(|s|vec![Value::Utf8(s)]).collect();Ok(t)
}
/// Each field is an independently compressed semantic segment.
pub fn write(mut w:impl Write,t:&Table)->io::Result<()>{
 let mut validated=Vec::new();structure::write(&mut validated,t,&[(0..t.fields.len()).collect()])?;
 let mut segments=Vec::new();let mut total=0usize;let mut decoded=0usize;
 for (i,f) in t.fields.iter().enumerate(){
 let sub=Table{fields:vec![f.clone()],rows:t.rows.iter().map(|r|vec![r[i].clone()]).collect()};
 let mut raw=Vec::new();structure::write(&mut raw,&sub,&[vec![0]])?;
 decoded=decoded.checked_add(raw.len()).filter(|x|*x<=LIMIT).ok_or_else(bad)?;
 let mut rle=Vec::new();density::write(&mut rle,&sub,&[vec![0]])?;
 let z=zstd::bulk::compress(&raw,3)?;
 let (mut codec,mut p)=if z.len()<raw.len()&&z.len()<rle.len(){(2,z)}else if rle.len()<raw.len(){(1,rle)}else{(0,raw.clone())};
 for (id,delta) in [(3,false),(4,true)]{if let Some(candidate)=typed(&sub,delta)?{if candidate.len()<p.len(){codec=id;p=candidate;}}}
 if let Some(candidate)=dictionary_payload(&sub)?{if candidate.len()<p.len(){codec=5;p=candidate;}}
 total=total.checked_add(p.len()).filter(|x|*x<=LIMIT).ok_or_else(bad)?;
 segments.push((f.id,codec,raw.len(),p));
 }
 w.write_all(b"MORPH007")?;put(&mut w,segments.len())?;put(&mut w,t.rows.len())?;
 for (id,c,n,p) in &segments{w.write_all(&id.to_le_bytes())?;w.write_all(&[*c])?;put(&mut w,*n)?;put(&mut w,p.len())?;}
 for (_,_,_,p) in segments{w.write_all(&p)?;}Ok(())
}
pub fn project(mut r:impl Read+Seek,ids:&[u32])->io::Result<Table>{
 let mut magic=[0;8];r.read_exact(&mut magic)?;if &magic!=b"MORPH004"&& &magic!=b"MORPH005"&& &magic!=b"MORPH007"{return Err(bad())}
 let n=num(&mut r)?;let rows=num(&mut r)?;if n==0||n>256||rows>100000||n*rows>1000000{return Err(bad())}
 let mut entries=Vec::new();let mut total=0usize;let mut decoded=0usize;
 for _ in 0..n{let id=num(&mut r)? as u32;let mut c=[0];r.read_exact(&mut c)?;let raw=num(&mut r)?;let size=num(&mut r)?;
 if id==0||entries.iter().any(|(i,_,_,_)|*i==id)||c[0]>(if &magic==b"MORPH007"{5}else if &magic==b"MORPH005"{4}else{2})||raw==0||size==0||size>raw||(c[0]==0&&size!=raw){return Err(bad())}
 total=total.checked_add(size).filter(|x|*x<=LIMIT).ok_or_else(bad)?;decoded=decoded.checked_add(raw).filter(|x|*x<=LIMIT).ok_or_else(bad)?;entries.push((id,c[0],raw,size));}
 let start=r.stream_position()?;if r.seek(SeekFrom::End(0))?!=start.checked_add(total as u64).ok_or_else(bad)?{return Err(bad())}r.seek(SeekFrom::Start(start))?;
 let mut out=Table{fields:Vec::new(),rows:vec![Vec::new();rows]};
 for (id,c,raw,size) in entries{if !ids.is_empty()&&!ids.contains(&id){r.seek(SeekFrom::Current(size as i64))?;continue}
 let mut p=vec![0;size];r.read_exact(&mut p)?;
 let t=match c{0=>structure::project(Cursor::new(p),&[])?,1=>density::read(&p[..])?,2=>{let b=zstd::bulk::decompress(&p,raw)?;if b.len()!=raw{return Err(bad())}structure::project(Cursor::new(b),&[])?},3=>decode_typed(&p,rows,false)?,4=>decode_typed(&p,rows,true)?,5=>decode_dictionary(&p,rows)?,_=>return Err(bad())};
 if t.fields.len()!=1||t.fields[0].id!=id||t.rows.len()!=rows||out.fields.iter().any(|f|f.name==t.fields[0].name){return Err(bad())}
 let mut check=Vec::new();structure::write(&mut check,&t,&[vec![0]])?;if check.len()!=raw{return Err(bad())}
 out.fields.extend(t.fields);for (a,b) in out.rows.iter_mut().zip(t.rows){a.extend(b);}
 }
 if !ids.is_empty()&&out.fields.len()!=ids.len(){return Err(bad())}Ok(out)
}
#[cfg(test)]mod tests{use super::*;use crate::{identity,structure::{Field,Kind,Value}};
#[test]fn projection(){let t=Table{fields:vec![Field{id:1,name:"x".into(),kind:Kind::I64,nullable:false},Field{id:2,name:"s".into(),kind:Kind::Utf8,nullable:false}],rows:vec![vec![Value::I64(42),Value::Utf8("repeat".into())];1000]};let mut b=Vec::new();write(&mut b,&t).unwrap();let d=project(Cursor::new(&b),&[]).unwrap();assert_eq!(d,t);assert_eq!(identity::logical_id(&d).unwrap(),identity::logical_id(&t).unwrap());assert_eq!(project(Cursor::new(&b),&[2]).unwrap().rows[0],vec![Value::Utf8("repeat".into())]);assert!(project(Cursor::new(&b),&[3]).is_err());for i in [0,8,16,b.len()-1]{assert!(project(Cursor::new(&b[..i]),&[]).is_err());}}
}

#[cfg(test)] mod typed_tests{use super::*;use crate::structure::Field;#[test]fn typed_roundtrip(){let t=Table{fields:vec![Field{id:1,name:"n".into(),kind:Kind::I64,nullable:false}],rows:(0..1000).map(|i|vec![Value::I64(i*2)]).collect()};for delta in [false,true]{let p=typed(&t,delta).unwrap().unwrap();assert_eq!(decode_typed(&p,1000,delta).unwrap(),t);assert!(decode_typed(&p[..p.len()-1],1000,delta).is_err());}}}

#[cfg(test)]mod dictionary_tests{use super::*;use crate::structure::Field;#[test]fn dictionary_roundtrip(){let t=Table{fields:vec![Field{id:1,name:"s".into(),kind:Kind::Utf8,nullable:false}],rows:["Brasil","Japão","Brasil",""].iter().map(|s|vec![Value::Utf8((*s).into())]).collect()};let p=dictionary_payload(&t).unwrap().unwrap();assert_eq!(decode_dictionary(&p,4).unwrap(),t);assert!(decode_dictionary(&p[..p.len()-1],4).is_err());}}
