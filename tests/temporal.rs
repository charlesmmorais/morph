use morph_format::memory::{Change::*, Store};
use morph_format::structure::{Field, Kind, Table, Value::{self, I64, Null}};
use morph_format::temporal::{Point, Validity};
use std::{fs, io, path::PathBuf};

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}
fn temp(name: &str) -> Temp {
    Temp(std::env::temp_dir().join(format!("morph-temporal-{name}-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())))
}

const V: Validity = Validity { from: 30, until: 40 };
fn point(generation: u64, valid_at: i64) -> Point { Point { generation, valid_at } }
fn table(rows: Vec<Vec<Value>>) -> Table {
    Table {
        fields: [10, 20, 30, 40].into_iter().map(|id| Field {
            id, kind: Kind::I64, name: format!("f{id}"), nullable: id == 40,
        }).collect(),
        rows,
    }
}
fn row(id: i64, amount: i64, start: i64, end: Value) -> Vec<Value> {
    vec![I64(id), I64(amount), I64(start), end]
}
fn put(store: &mut Store, t: &Table) -> io::Result<()> {
    store.commit(store.history().head(), &[Put(42, t, &[vec![0,1,2,3]])])?;
    Ok(())
}

#[test]
fn retroactive_correction_after_reopen() -> io::Result<()> {
    let path = temp("retro");
    let mut s = Store::create(&path.0)?;
    put(&mut s, &table(vec![row(7, 100, 1, Null)]))?;
    put(&mut s, &table(vec![row(7, 120, 10, Null), row(7, 100, 1, I64(10))]))?;
    drop(s);
    let s = Store::open(&path.0)?;
    let h = s.history();
    assert!(h.as_of(0).is_err());
    assert!(h.as_of(3).is_err());
    assert_eq!(h.as_of(1)?.id, h.snapshots()[0].id);
    let view = |g, t| h.valid_as_of(42, 10, V, point(g,t));
    assert!(view(2, 0)?.rows.is_empty());
    for (g, day, expected) in [(1,12,100), (2,1,100), (2,9,100), (2,10,120),
                               (2,12,120), (2,i64::MAX,120)] {
        assert_eq!(view(g,day)?.rows[0][1], I64(expected));
    }
    let d = h.diff_at(42, 10, V, point(1,12), point(2,12))?;
    assert_eq!(d.changes.len(), 1);
    assert_eq!(d.changes[0].before, Some(row(7,100,1,Null)));
    assert_eq!(d.changes[0].after, Some(row(7,120,10,Null)));
    assert_eq!(h.diff_at(42,10,V,point(2,9),point(2,10))?.changes.len(), 1);
    assert!(h.diff(42,10,1,2).is_err());
    Ok(())
}

#[test]
fn stable_keys_and_object_lifecycle() -> io::Result<()> {
    let path = temp("diff");
    let mut s = Store::create(&path.0)?;
    let mut a = table(vec![row(3,3,1,Null), row(1,1,1,Null), row(4,4,1,Null)]);
    put(&mut s, &a)?;
    a.rows.reverse();
    s.commit(s.history().head(), &[Put(42,&a,&[vec![0],vec![1,2,3]])])?;
    put(&mut s, &table(vec![row(4,4,1,Null),row(2,2,1,Null),row(3,30,1,Null)]))?;
    s.commit(s.history().head(), &[Delete(42)])?;
    let h = s.history();
    assert!(h.diff(42,10,1,2)?.changes.is_empty());
    let d = h.diff(42,10,2,3)?;
    assert_eq!(d.changes.iter().map(|c| (c.key,c.before.is_some(),c.after.is_some()))
        .collect::<Vec<_>>(), [(1,true,false),(2,false,true),(3,true,true)]);
    assert!(h.diff(42,10,3,4)?.changes.iter().all(|c| c.after.is_none()));
    assert_eq!(h.diff(42,10,4,3)?.changes.len(), 3);
    assert!(h.diff(99,10,1,2).is_err());
    assert!(h.diff(42,10,1,9).is_err());
    assert!(h.valid_as_of(42,10,V,point(4,1)).is_err());
    Ok(())
}

#[test]
fn reject_invalid_timelines_even_outside_query() -> io::Result<()> {
    let path = temp("bad");
    let mut s = Store::create(&path.0)?;
    for rows in [
        vec![row(1,1,3,I64(3))], vec![row(1,1,4,I64(3))],
        vec![row(1,1,1,Null),row(1,2,4,Null)],
        vec![row(1,1,1,I64(5)),row(1,2,4,I64(6))],
        vec![row(1,1,1,I64(5)),row(1,2,1,I64(6))],
    ] {
        put(&mut s, &table(rows))?;
        let g = s.history().snapshots().len() as u64;
        assert!(s.history().valid_as_of(42,10,V,point(g,0)).is_err());
    }
    let mut t = table(vec![row(2,5,-3,Null)]);
    put(&mut s,&t)?;
    t.fields[1].name = "new_name".into();
    put(&mut s,&t)?;
    let h = s.history();
    assert!(h.diff(42,10,6,7).is_err());
    for key in [30,40,99] {
        assert!(h.valid_as_of(42,key,V,point(6,0)).is_err());
    }
    assert!(h.valid_as_of(42,10,Validity { from: 30, until: 30 },point(6,0)).is_err());
    Ok(())
}
