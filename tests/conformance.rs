use morph_format::{identity,structure};
use std::io::Cursor;
fn unhex(s:&str)->Vec<u8>{(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()}
#[test]
fn independent_vectors(){
 let path=std::env::var("MORPH_GOLDEN").expect("run Python golden generator first");
 let data=std::fs::read_to_string(path).unwrap();
 let v:Vec<_>=data.lines().collect();
 let a=unhex(v[0]);let b=unhex(v[1]);
 for (bytes,physical) in [(&a,v[3]),(&b,v[4])]{
 let t=structure::project(Cursor::new(bytes),&[]).unwrap();
 assert_eq!(identity::hex(&identity::logical_id(&t).unwrap()),v[2]);
 assert_eq!(identity::hex(&identity::physical_id(&bytes[..]).unwrap()),physical);
 for n in 0..bytes.len(){assert!(structure::project(Cursor::new(&bytes[..n]),&[]).is_err());}
 }
}
