//! Retroactive correction: compare what was known at generations 1 and 2.
use morph_format::memory::{Change::Put, Store};
use morph_format::structure::{Field, Kind, Table, Value::{I64, Null}};
use morph_format::temporal::{Point, Validity};
use std::io;

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("provide a NEW file path");
    let mut store = Store::create(&path)?;
    let mut t = Table {
        fields: ["id", "amount", "from", "until"].iter().enumerate().map(|(i, name)|
            Field { id: i as u32 + 1, name: name.to_string(), kind: Kind::I64, nullable: i == 3 }
        ).collect(),
        rows: vec![vec![I64(7), I64(100), I64(1), Null]],
    };
    let groups = [vec![0, 1, 2, 3]];
    let a = store.commit(None, &[Put(42, &t, &groups)])?;
    t.rows[0][3] = I64(10);
    t.rows.push(vec![I64(7), I64(120), I64(10), Null]);
    store.commit(Some(a), &[Put(42, &t, &groups)])?;
    drop(store);
    let store = Store::open(path)?;
    let h = store.history();
    let v = Validity { from: 3, until: 4 };
    let point = |generation| Point { generation, valid_at: 12 };
    for g in 1..=2 {
        let view = h.valid_as_of(42, 1, v, point(g))?;
        println!("generation {g}, day 12: {:?}", view.rows[0][1]);
    }
    let delta = h.diff_at(42, 1, v, point(1), point(2))?;
    assert_eq!(delta.changes.len(), 1);
    println!("{:?}", delta.changes);
    Ok(())
}
