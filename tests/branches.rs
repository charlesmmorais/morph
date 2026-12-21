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
fn historical_forks_share_segments_and_isolate_changes() -> io::Result<()> {
    let p = path("forks");
    let mut s = Store::create_branched(&p.0)?;
    let row = [vec![0,1]];
    let v1 = s.commit(None, &[Put(7,&table(1),&row)])?;
    let v2 = s.commit(Some(v1), &[Put(7,&table(2),&row), Put(8,&table(8),&row)])?;
    let v3 = s.commit(Some(v2), &[Put(7,&table(3),&row)])?;
    let size = s.history().valid_len();
    let a = s.fork("case-A", v2)?;
    assert_eq!(s.history().valid_len() - size, 119);
    let b = s.fork("case-B", v2)?;
    let a2 = s.commit_on("case-A",Some(a),&[Put(7,&table(20),&row),Delete(8)])?;
    let b2 = s.commit_on("case-B",Some(b),&[Put(7,&table(30),&row)])?;
    let v4 = s.commit(Some(v3), &[Put(7,&table(4),&row)])?;
    let child = s.fork("nested", a2)?;
    drop(s);
    let s = Store::open(&p.0)?;
    let h = s.history();
    assert_eq!(h.head(),Some(child));
    assert_eq!(h.branch_head("main"),Some(v4));
    assert_eq!(h.branch_head("case-A"),Some(a2));
    assert_eq!(h.branch_head("case-B"),Some(b2));
    assert!(h.branch_as_of("case-A",3).is_err());
    assert!(h.branch_as_of("main",10).is_err());
    assert_eq!(h.branch_as_of("case-A",5)?.id,a);
    assert_eq!(h.branch_as_of("main",7)?.id,v3);
    assert_eq!(h.as_of(4)?.parent,v2);
    for g in [4,5] {
        assert_eq!(h.as_of(g)?.objects()[&7].range,h.as_of(2)?.objects()[&7].range);
    }
    for (id,n) in [(a,2),(b,2),(a2,20),(b2,30),(v4,4),(child,20)] {
        assert_eq!(h.read(id,7)?,table(n));
    }
    assert!(h.read(child,8).is_err());
    assert_eq!(h.read(b2,8)?,table(8));
    assert_eq!(h.read(v4,8)?,table(8));
    assert_eq!(h.diff(7,2,6,7)?.changes.len(),1);
    Ok(())
}

#[test]
fn invalid_operations_leave_history_unchanged() -> io::Result<()> {
    let p = path("reject-branch");
    let mut s = Store::create_branched(&p.0)?;
    assert!(s.fork("x",[0;32]).is_err());
    let row = [vec![0,1]];
    let a = s.commit(None,&[Put(1,&table(1),&row)])?;
    let b = s.fork("audit",a)?;
    let old = s.history().valid_len();
    for name in ["main","audit","","a/b","a b","á",&"x".repeat(64)] {
        assert!(s.fork(name,a).is_err());
    }
    assert!(s.fork("new",[55;32]).is_err());
    assert!(s.commit_on("new",None,&[Delete(1)]).is_err());
    assert!(s.commit_on("audit",Some(a),&[Delete(1)]).is_err());
    assert!(s.commit_on("audit",Some(b),&[]).is_err());
    assert!(s.commit(Some(b),&[Delete(1)]).is_err());
    assert_eq!(s.history().valid_len(),old);
    let c = s.commit_on("audit",Some(b),&[Put(2,&table(3),&row)])?;
    assert!(s.commit_on("audit",Some(b),&[Delete(1)]).is_err());
    assert!(s.commit(Some(a),&[Put(2,&table(4),&row)]).is_err());
    assert_eq!(s.history().head(),Some(c));
    let old_path = path("linear");
    let mut linear = Store::create(&old_path.0)?;
    let first = linear.commit(None,&[Put(1,&table(1),&row)])?;
    assert!(linear.fork("audit",first).is_err());
    assert!(!linear.history().is_branched());
    Ok(())
}

#[test]
fn torn_fork_and_invalid_links() -> io::Result<()> {
    let p = path("branch-tail");
    let mut s = Store::create_branched(&p.0)?;
    let row = [vec![0,1]];
    let a = s.commit(None,&[Put(1,&table(1),&row)])?;
    let b = s.commit(Some(a),&[Put(1,&table(2),&row)])?;
    let start = s.history().valid_len();
    s.fork("work",a)?;
    drop(s);
    let data = fs::read(&p.0)?;
    for cut in start..data.len() {
        let h = History::recover(&data[..cut])?;
        assert_eq!(h.head(),Some(b));
        assert_eq!(h.branch_head("work"),None);
        assert_eq!(h.valid_len(),start);
    }
    for offset in [12,44,76,77] {
        let mut broken = data.clone();
        broken[start+offset] ^= 128;
        let end = broken.len()-32;
        let digest = Sha256::new().chain_update(b"MORPH:MSID:v2\0")
            .chain_update(&broken[start+4..end]).finalize();
        broken[end..].copy_from_slice(&digest);
        assert!(History::decode(&broken).is_err());
        assert_eq!(History::recover(&broken)?.head(),Some(b));
    }
    Ok(())
}

#[test]
fn independent_branch_vector() -> io::Result<()> {
    let hex = include_str!("branches.hex").trim();
    let bytes: Vec<_> = (0..hex.len()).step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let h = History::decode(&bytes)?;
    assert_eq!(h.as_of(3)?.parent,h.as_of(1)?.id);
    assert_eq!(h.read(h.branch_head("main").unwrap(),42)?.rows[0][0],Value::I64(110));
    assert_eq!(h.read(h.branch_head("case-A").unwrap(),42)?.rows[0][0],Value::I64(120));
    let p = path("branch-vector");
    let mut s = Store::create_branched(&p.0)?;
    let row = [vec![0]];
    let mut t = h.read(h.as_of(1)?.id,42)?;
    let a = s.commit(None,&[Put(42,&t,&row)])?;
    t.rows[0][0] = Value::I64(110);
    s.commit(Some(a),&[Put(42,&t,&row)])?;
    let b = s.fork("case-A",a)?;
    t.rows[0][0] = Value::I64(120);
    s.commit_on("case-A",Some(b),&[Put(42,&t,&row)])?;
    drop(s);
    assert_eq!(fs::read(&p.0)?,bytes);
    Ok(())
}
