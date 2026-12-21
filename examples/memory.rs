use morph_format::memory::{Change::Put, Store};
use morph_format::structure::{Field, Kind, Table, Value};
use std::io;

fn main() -> io::Result<()> {
    let path = std::env::args_os().nth(1).expect("provide a NEW file path");
    let mut store = Store::create(&path)?;
    let mut table = Table {
        fields: vec![Field { id: 1, name: "count".into(), kind: Kind::I64, nullable: false }],
        rows: vec![vec![Value::I64(10)]],
    };
    let groups = [vec![0]];
    let a = store.commit(None, &[Put(7, &table, &groups), Put(42, &table, &groups)])?;
    table.rows[0][0] = Value::I64(11);
    let b = store.commit(Some(a), &[Put(42, &table, &groups)])?;
    drop(store);
    let store = Store::open(path)?;
    let history = store.history();
    assert_eq!(history.read(a, 42)?.rows[0][0], Value::I64(10));
    assert_eq!(history.read(b, 42)?, table);
    assert_eq!(history.snapshots()[0].objects()[&7].range,
               history.snapshots()[1].objects()[&7].range);
    println!("2 snapshots, object 42: 10 -> 11, object 7 shared, {} bytes", history.valid_len());
    Ok(())
}
