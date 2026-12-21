//! Fork two scenarios from the same historical snapshot, then compare them.
use morph_format::memory::{Change::Put, Store};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::io;

fn table(amount: i64) -> Table {
    Table {
        fields: ["key","amount"].iter().enumerate().map(|(i,name)| Field {
            id: i as u32 + 1, name: name.to_string(), kind: Kind::I64, nullable: false,
        }).collect(),
        rows: vec![vec![I64(7),I64(amount)]],
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("provide a NEW file path");
    let mut s = Store::create_branched(&path)?;
    let groups = [vec![0,1]];
    let v1 = s.commit(None,&[Put(42,&table(90),&groups)])?;
    let v2 = s.commit(Some(v1),&[Put(42,&table(100),&groups)])?;
    let v3 = s.commit(Some(v2),&[Put(42,&table(110),&groups)])?;
    let a = s.fork("case-A",v2)?;
    let b = s.fork("case-B",v2)?;
    s.commit_on("case-A",Some(a),&[Put(42,&table(120),&groups)])?;
    s.commit_on("case-B",Some(b),&[Put(42,&table(80),&groups)])?;
    s.commit(Some(v3),&[Put(42,&table(115),&groups)])?;
    drop(s);
    let s = Store::open(path)?;
    let h = s.history();
    for (name,value) in [("main",115),("case-A",120),("case-B",80)] {
        let tip = h.branch_as_of(name,8)?;
        assert_eq!(h.read(tip.id,42)?,table(value));
        println!("{name} @ G{} = {value}",tip.generation);
    }
    println!("A -> B: {:?}",h.diff(42,1,6,7)?.changes);
    Ok(())
}
