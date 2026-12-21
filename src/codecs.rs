//! Experimental typed codec primitives. Not yet wired into MORPH004.
use std::io;
const MAX:usize=1_000_000;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"invalid typed codec")}
/// Wrapping deltas preserve every i64 bit pattern, including overflow.
pub fn delta_encode(v:&[i64])->Vec<i64>{let mut p=0i64;v.iter().map(|&x|{let d=x.wrapping_sub(p);p=x;d}).collect()}
pub fn delta_decode(v:&[i64])->Vec<i64>{let mut p=0i64;v.iter().map(|&d|{p=p.wrapping_add(d);p}).collect()}
/// Pack unsigned integers using a fixed width, least-significant bit first.
pub fn pack(v:&[u64],width:u8)->io::Result<Vec<u8>>{if width>64||v.len()>MAX{return Err(bad())}let w=width as usize;let mut b=vec![0;(v.len()*w+7)/8];for (i,&x) in v.iter().enumerate(){if w<64&&x>>w!=0{return Err(bad())}for j in 0..w{let k=i*w+j;b[k/8]|=(((x>>j)&1)as u8)<<(k%8);}}Ok(b)}
pub fn unpack(b:&[u8],n:usize,width:u8)->io::Result<Vec<u64>>{if width>64||n>MAX{return Err(bad())}let w=width as usize;let bits=n*w;if b.len()!=(bits+7)/8{return Err(bad())}if bits%8!=0&&b.last().copied().unwrap_or(0)>>(bits%8)!=0{return Err(bad())}Ok((0..n).map(|i|{let mut x=0u64;for j in 0..w{let k=i*w+j;x|=(((b[k/8]>>(k%8))&1)as u64)<<j;}x}).collect())}
/// First-occurrence dictionary; exact UTF-8 equality.
pub fn dictionary(v:&[String])->io::Result<(Vec<String>,Vec<u32>)>{if v.len()>MAX{return Err(bad())}let mut map=std::collections::HashMap::new();let mut dict=Vec::new();let mut ids=Vec::new();for x in v{let id=if let Some(&i)=map.get(x){i}else{let i=dict.len() as u32;dict.push(x.clone());map.insert(x.clone(),i);i};ids.push(id);}Ok((dict,ids))}
pub fn undictionary(d:&[String],ids:&[u32])->io::Result<Vec<String>>{if ids.len()>MAX||d.len()>MAX{return Err(bad())}let mut total=0usize;let mut out=Vec::new();for &i in ids{let s=d.get(i as usize).ok_or_else(bad)?;total=total.checked_add(s.len()).filter(|n|*n<=16*1024*1024).ok_or_else(bad)?;out.push(s.clone());}Ok(out)}
#[cfg(test)]mod tests{use super::*;#[test]fn roundtrip(){let v=[i64::MIN,i64::MAX,0,-1];assert_eq!(delta_decode(&delta_encode(&v)),v);for w in 0..=64{let x=if w==64{u64::MAX}else{(1u64<<w)-1};let a=[0,x,0];assert_eq!(unpack(&pack(&a,w).unwrap(),3,w).unwrap(),a);}let v=vec!["Olá".into(),"x".into(),"Olá".into()];let(d,i)=dictionary(&v).unwrap();assert_eq!(undictionary(&d,&i).unwrap(),v);assert!(undictionary(&d,&[99]).is_err());assert!(unpack(&[255],1,1).is_err());}}
