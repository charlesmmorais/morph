//! EXP-003: lossless typed payload microbenchmark, not container performance.
use morph_format::codecs;
use std::{time::Instant,hint::black_box};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let n=10000usize;
 println!("distribution,codec,rep,raw_bytes,payload_bytes,encode_ns,decode_ns");
 for rep in 0..12{
 for (name,v) in [("monotonic",(0..n as u64).map(|i|i*2).collect::<Vec<_>>()),("narrow",(0..n as u64).map(|i|i%16).collect()),("wide",(0..n as u64).map(|i|i.wrapping_mul(0x9e3779b97f4a7c15)).collect())]{
 let raw:Vec<u8>=v.iter().flat_map(|x|x.to_le_bytes()).collect();
 let start=Instant::now();let w=(64-v.iter().copied().max().unwrap_or(0).leading_zeros()) as u8;let p=codecs::pack(&v,w)?;let enc=start.elapsed().as_nanos();
 let start=Instant::now();let d=codecs::unpack(&p,n,w)?;let dec=start.elapsed().as_nanos();assert_eq!(d,v);black_box(d);
 if rep>=2{println!("{name},pack,{},{},{},{enc},{dec}",rep-2,raw.len(),p.len()+1);}
 let start=Instant::now();let signed:Vec<i64>=v.iter().map(|&x|x as i64).collect();let delta=codecs::delta_encode(&signed);let u:Vec<u64>=delta.iter().map(|&x|x as u64).collect();let w=(64-u.iter().copied().max().unwrap_or(0).leading_zeros()) as u8;let p=codecs::pack(&u,w)?;let enc=start.elapsed().as_nanos();
 let start=Instant::now();let d=codecs::delta_decode(&codecs::unpack(&p,n,w)?.into_iter().map(|x|x as i64).collect::<Vec<_>>());let dec=start.elapsed().as_nanos();assert_eq!(d,signed);black_box(d);
 if rep>=2{println!("{name},delta_pack,{},{},{},{enc},{dec}",rep-2,raw.len(),p.len()+1);}
 let start=Instant::now();let p=zstd::bulk::compress(&raw,3)?;let enc=start.elapsed().as_nanos();let start=Instant::now();let d=zstd::bulk::decompress(&p,raw.len())?;let dec=start.elapsed().as_nanos();assert_eq!(d,raw);black_box(d);
 if rep>=2{println!("{name},zstd,{},{},{},{enc},{dec}",rep-2,raw.len(),p.len());}
 }
 }Ok(())
}
