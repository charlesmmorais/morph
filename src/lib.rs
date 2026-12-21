#![forbid(unsafe_code)]
pub mod structure;
pub mod graph;
pub mod evolution;
pub mod horizon;
pub mod identity;
pub mod memory;
pub mod compaction;
pub mod merge;
pub mod temporal;
pub mod density;
pub mod semantic;
use std::io::{self, Read, Write};
const MAGIC: &[u8; 8] = b"MORPH001";
const MAX_CELLS: usize = 1_000_000;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout { Row, Column }
#[derive(Debug, PartialEq, Eq)]
pub struct Dataset { pub rows: usize, pub cols: usize, pub cells: Vec<i64> }
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "invalid MORPH Genesis file") }
fn count(rows: usize, cols: usize) -> io::Result<usize> {
    if cols == 0 || cols > 65_536 { return Err(invalid()); }
    rows.checked_mul(cols).filter(|n| *n <= MAX_CELLS).ok_or_else(invalid)
}
pub fn write(mut out: impl Write, data: &Dataset, layout: Layout) -> io::Result<()> {
    if count(data.rows, data.cols)? != data.cells.len() { return Err(invalid()); }
    out.write_all(MAGIC)?;
    out.write_all(&[if layout == Layout::Row {0} else {1},0,0,0])?;
    out.write_all(&(data.rows as u64).to_le_bytes())?;
    out.write_all(&(data.cols as u32).to_le_bytes())?;
    for i in 0..data.cells.len() {
        let j = if layout == Layout::Row {i} else {(i % data.rows)*data.cols + i/data.rows};
        out.write_all(&data.cells[j].to_le_bytes())?;
    }
    Ok(())
}
pub fn read(mut input: impl Read) -> io::Result<(Dataset, Layout)> {
    let mut h = [0u8;24]; input.read_exact(&mut h)?;
    if &h[..8] != MAGIC || h[9..12] != [0,0,0] {return Err(invalid());}
    let layout = match h[8] {0=>Layout::Row,1=>Layout::Column,_=>return Err(invalid())};
    let rows = usize::try_from(u64::from_le_bytes(h[12..20].try_into().unwrap())).map_err(|_|invalid())?;
    let cols = u32::from_le_bytes(h[20..24].try_into().unwrap()) as usize;
    let n = count(rows,cols)?;
    let mut cells = vec![0;n];
    for i in 0..n {
        let mut b=[0;8]; input.read_exact(&mut b)?;
        let j=if layout==Layout::Row {i} else {(i%rows)*cols+i/rows};
        cells[j]=i64::from_le_bytes(b);
    }
    if input.read(&mut [0;1])? != 0 {return Err(invalid());}
    Ok((Dataset{rows,cols,cells},layout))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn layouts_preserve_values() {
        let d=Dataset{rows:2,cols:3,cells:vec![1,-2,3,4,5,6]};
        let mut a=vec![]; let mut b=vec![];
        write(&mut a,&d,Layout::Row).unwrap(); write(&mut b,&d,Layout::Column).unwrap();
        assert_ne!(a,b); assert_eq!(read(&a[..]).unwrap().0,d); assert_eq!(read(&b[..]).unwrap().0,d);
        for i in 0..a.len() {assert!(read(&a[..i]).is_err());}
        a.push(0); assert!(read(&a[..]).is_err());
    }
    #[test] fn empty() {
        let d=Dataset{rows:0,cols:2,cells:vec![]}; let mut b=vec![];
        write(&mut b,&d,Layout::Column).unwrap(); assert_eq!(read(&b[..]).unwrap().0,d);
    }
}

pub mod codecs;

pub mod hybrid;
