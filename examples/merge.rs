//! Consolidate two scenarios into a third branch without overwriting either.
use morph_format::memory::{Change::Put, Store};
use morph_format::merge::{Conflict, Side};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::io;

fn table(amount: i64, score: i64) -> Table {
    Table {
        fields: ["key","amount","score"].iter().enumerate().map(|(i,name)| Field {
            id: i as u32 + 1, name: name.to_string(), kind: Kind::I64, nullable: false,
        }).collect(),
        rows: vec![vec![I64(7),I64(amount),I64(score)]],
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("provide a NEW file path");
    let mut s = Store::create_branched(&path)?;
    let g = [vec![0,1,2]];
    let base = s.commit(None,&[Put(42,&table(100,5),&g)])?;
    let a = s.fork("case-A",base)?;
    let b = s.fork("case-B",base)?;
    let a1 = s.commit_on("case-A",Some(a),&[Put(42,&table(120,5),&g)])?;
    s.commit_on("case-B",Some(b),&[Put(42,&table(80,8),&g)])?;
    s.fork("review",a1)?;
    let mut plan = s.history().plan_merge("review","case-B",42,1)?;
    println!("Conflicts: {:?}",plan.conflicts());
    // Demonstration policy: keep the reviewed amount from A.
    plan.resolve(Conflict { row:7, field:Some(2) },Side::Target)?;
    assert_eq!(s.history().preview_merge(&plan)?,table(120,8));
    let result = s.commit_merge(&plan)?;
    drop(s);
    let s = Store::open(path)?;
    assert_eq!(s.history().read(result,42)?,table(120,8));
    println!("review: amount=120, score=8");
    Ok(())
}
