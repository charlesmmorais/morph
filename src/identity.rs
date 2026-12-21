//! Domain-separated SHA-256 identities for versioned logical profiles.
use sha2::{Digest,Sha256};
use std::io::{self,Read,Seek,SeekFrom};
use crate::structure::{self,Table};
pub type Id=[u8;32];
fn hash(domain:&[u8],parts:&[&[u8]])->Id{
 let mut h=Sha256::new();h.update(domain);for p in parts{h.update(p);}h.finalize().into()
}
/// A profile must provide a deterministic, validated canonical representation.
pub trait LogicalProfile{
 const PROFILE_ID:u32;
 const CANONICAL_VERSION:u32;
 fn canonical_bytes(&self)->io::Result<Vec<u8>>;
}
impl LogicalProfile for Table{
 const PROFILE_ID:u32=1;
 const CANONICAL_VERSION:u32=1;
 fn canonical_bytes(&self)->io::Result<Vec<u8>>{
  let mut bytes=Vec::new();
  structure::write(&mut bytes,self,&[(0..self.fields.len()).collect()])?;
  Ok(bytes)
 }
}
pub fn logical_id<P:LogicalProfile>(value:&P)->io::Result<Id>{
 let bytes=value.canonical_bytes()?;
 Ok(hash(b"MORPH:MLID:v1\0",&[&P::PROFILE_ID.to_le_bytes(),&P::CANONICAL_VERSION.to_le_bytes(),&bytes]))
}
pub fn physical_id(mut reader:impl Read)->io::Result<Id>{
 let mut h=Sha256::new();h.update(b"MORPH:MPID:v1\0");let mut buf=[0;8192];
 loop{let n=reader.read(&mut buf)?;if n==0{break}h.update(&buf[..n]);}
 Ok(h.finalize().into())
}
/// Verify both identities against trusted expected values. Reader must remain immutable.
pub fn verify_table(mut reader:impl Read+Seek,mlid:Id,mpid:Id)->io::Result<bool>{
 reader.seek(SeekFrom::Start(0))?;
 if physical_id(&mut reader)?!=mpid{return Ok(false)}
 reader.seek(SeekFrom::Start(0))?;
 Ok(logical_id(&structure::project(reader,&[])?)?==mlid)
}
/// Ordered Merkle root over canonical chunks; odd nodes are promoted unchanged.
/// The root commits to leaf count. Chunk boundaries are the profile's responsibility.
pub fn merkle_root(chunks:&[&[u8]])->Id{
 let count=(chunks.len() as u64).to_le_bytes();
 let mut nodes:Vec<Id>=chunks.iter().map(|c|hash(b"MORPH:LEAF:v1\0",&[c])).collect();
 if nodes.is_empty(){return hash(b"MORPH:ROOT:v1\0",&[&count])}
 while nodes.len()>1{nodes=nodes.chunks(2).map(|p|if p.len()==1{p[0]}else{hash(b"MORPH:NODE:v1\0",&[&p[0],&p[1]])}).collect();}
 hash(b"MORPH:ROOT:v1\0",&[&count,&nodes[0]])
}
pub fn hex(id:&Id)->String{id.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("")}
#[cfg(test)]
mod tests{
 use super::*;use crate::structure::{Field,Kind,Value};use std::io::Cursor;
 #[test]fn invariant(){
 let t=Table{fields:vec![Field{id:1,name:"id".into(),kind:Kind::I64,nullable:false},Field{id:2,name:"name".into(),kind:Kind::Utf8,nullable:true}],rows:vec![vec![Value::I64(1),Value::Utf8("Olá".into())],vec![Value::I64(2),Value::Null]]};
 let mut a=vec![];let mut b=vec![];structure::write(&mut a,&t,&[vec![0,1]]).unwrap();structure::write(&mut b,&t,&[vec![0],vec![1]]).unwrap();
 let l=logical_id(&t).unwrap();assert_eq!(logical_id(&structure::project(Cursor::new(&b),&[]).unwrap()).unwrap(),l);
 let p=physical_id(&a[..]).unwrap();assert_ne!(p,physical_id(&b[..]).unwrap());assert!(verify_table(Cursor::new(&a),l,p).unwrap());
 a[0]^=1;assert!(!verify_table(Cursor::new(&a),l,p).unwrap());
 let mut changed=t.clone();changed.rows[0][0]=Value::I64(3);assert_ne!(logical_id(&changed).unwrap(),l);
 }
 #[test]fn merkle_order(){assert_ne!(merkle_root(&[b"a",b"b"]),merkle_root(&[b"b",b"a"]));assert_ne!(merkle_root(&[b"a"]),merkle_root(&[b"a",b"a"]));assert_ne!(merkle_root(&[]),merkle_root(&[b""]));}
}
