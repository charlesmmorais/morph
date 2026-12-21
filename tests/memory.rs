use morph_format::memory::{Change::*, History, Store};
use morph_format::structure::{Field, Kind, Table, Value};
use sha2::{Digest, Sha256};
use std::{fs, io, path::PathBuf};

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}
fn path(name: &str) -> Temp {
    Temp(std::env::temp_dir().join(format!("morph-{name}-{}-{:?}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())))
}
fn table(n: i64) -> Table {
    Table {
        fields: (1..=2).map(|id| Field {
            id, name: format!("f{id}"), kind: Kind::I64, nullable: false,
        }).collect(),
        rows: vec![vec![Value::I64(n), Value::I64(42)]],
    }
}

#[test]
fn history_sharing_and_lock() -> io::Result<()> {
    let p = path("sharing");
    let mut s = Store::create(&p.0)?;
    assert!(Store::create(&p.0).is_err());
    assert!(Store::open(&p.0).is_err());
    let row = [vec![0, 1]];
    let col = [vec![0], vec![1]];
    let a = s.commit(None, &[Put(42, &table(9), &row), Put(7, &table(1), &row)])?;
    let b = s.commit(Some(a), &[Put(7, &table(1), &col)])?;
    let c = s.commit(Some(b), &[Put(42, &table(10), &row)])?;
    let d = s.commit(Some(c), &[Delete(42)])?;
    assert!(s.commit(Some(d), &[Put(42, &table(0), &row)]).is_err());
    drop(s);
    let s = Store::open(&p.0)?;
    let h = s.history();
    let v = h.snapshots();
    assert_eq!(v.len(), 4);
    assert_eq!(v[1].parent, a);
    assert_ne!(a, b);
    assert_eq!(v[0].objects()[&7].mlid, v[1].objects()[&7].mlid);
    assert_ne!(v[0].objects()[&7].mpid, v[1].objects()[&7].mpid);
    assert_eq!(v[0].objects()[&42].range, v[1].objects()[&42].range);
    assert_eq!(v[1].objects()[&7].range, v[3].objects()[&7].range);
    assert_eq!(h.read(a, 42)?, table(9));
    assert_eq!(h.read(c, 42)?, table(10));
    assert!(h.read(d, 42).is_err());
    assert_eq!(h.head(), Some(d));
    Ok(())
}

#[test]
fn every_cut_and_corruption() -> io::Result<()> {
    let p = path("cuts");
    let mut s = Store::create(&p.0)?;
    let row = [vec![0, 1]];
    let a = s.commit(None, &[Put(1, &table(1), &row)])?;
    let start = s.history().valid_len();
    let b = s.commit(Some(a), &[Put(2, &table(2), &row), Delete(1)])?;
    drop(s);
    let bytes = fs::read(&p.0)?;
    for cut in 0..bytes.len() {
        if cut < 8 {
            assert!(History::recover(&bytes[..cut]).is_err());
            continue;
        }
        let h = History::recover(&bytes[..cut])?;
        assert_eq!(h.head(), if cut < start { None } else { Some(a) });
        assert_eq!(h.valid_len(), if cut < start { 8 } else { start });
        assert_eq!(History::decode(&bytes[..cut]).is_ok(), cut == 8 || cut == start);
    }
    assert_eq!(History::decode(&bytes)?.head(), Some(b));
    for offset in start..bytes.len() {
        let mut broken = bytes.clone();
        broken[offset] ^= 1;
        assert!(History::decode(&broken).is_err());
        assert_eq!(History::recover(&broken)?.head(), Some(a));
    }
    // Recompute outer checksum so structural and inner identity checks are exercised.
    for offset in [4, 12, 44, 48, 56, 65, 66, 70, 74, 106, 138, 142] {
        let mut bad = bytes.clone();
        bad[start + offset] ^= 1;
        let end = bad.len() - 32;
        let hash = Sha256::new().chain_update(b"MORPH:MSID:v1\0")
            .chain_update(&bad[start + 4..end]).finalize();
        bad[end..].copy_from_slice(&hash);
        assert!(History::decode(&bad).is_err(), "offset {offset}");
    }
    fs::write(&p.0, &bytes[..bytes.len()-1])?;
    assert!(Store::open(&p.0).is_err());
    assert_eq!(fs::read(&p.0)?, &bytes[..bytes.len()-1]);
    Ok(())
}

#[test]
fn invalid_changes_do_not_append() -> io::Result<()> {
    let p = path("reject");
    let mut s = Store::create(&p.0)?;
    let row = [vec![0, 1]];
    assert!(s.commit(None, &[]).is_err());
    assert!(s.commit(None, &[Delete(1)]).is_err());
    assert!(s.commit(None, &[Put(0, &table(1), &row)]).is_err());
    assert!(s.commit(None, &[Put(1, &table(1), &[])]).is_err());
    assert!(s.commit(None, &[Put(1, &table(1), &row), Delete(1)]).is_err());
    assert_eq!(s.history().valid_len(), 8);
    let a = s.commit(None, &[Put(1, &table(1), &row)])?;
    assert!(s.commit(None, &[Delete(1)]).is_err());
    drop(s);
    assert_eq!(Store::open(&p.0)?.history().head(), Some(a));
    Ok(())
}

#[test]
fn independent_wire_vector() -> io::Result<()> {
    let p = path("vector");
    let mut store = Store::create(&p.0)?;
    let mut t = Table {
        fields: vec![Field { id: 1, name: "count".into(), kind: Kind::I64, nullable: false }],
        rows: vec![vec![Value::I64(10)]],
    };
    let groups = [vec![0]];
    let a = store.commit(None, &[Put(42, &t, &groups), Put(7, &t, &groups)])?;
    t.rows[0][0] = Value::I64(11);
    store.commit(Some(a), &[Put(42, &t, &groups)])?;
    drop(store);
    let data = fs::read(&p.0)?;
    let hex = data.iter().map(|x| format!("{x:02x}")).collect::<String>();
    assert_eq!(hex, include_str!("memory.hex").trim());
    Ok(())
}
