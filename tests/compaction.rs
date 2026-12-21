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
use morph_format::compaction::{Archive, Retention::*};
#[path = "../examples/compaction_lab.rs"]
mod lab;

#[test]
fn measure_and_verify_csv() -> io::Result<()> {
    let dir = path("exp-004");
    fs::create_dir(&dir.0)?;
    let actual = lab::measure(&dir.0);
    fs::remove_dir_all(&dir.0)?;
    assert_eq!(actual?,include_str!("../results/EXP-004/sizes.csv").replace("\r\n","\n"));
    Ok(())
}

fn fixture() -> Vec<u8> {
    let hex = include_str!("merge.hex").trim();
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect()
}

#[test]
fn exact_merge_restoration_and_no_clobber() -> io::Result<()> {
    let original = fixture();
    let h = History::decode(&original)?;
    let dest = path("full");
    let output = path("restore");
    h.compact_to(&dest.0,All)?;
    let before = fs::read(&dest.0)?;
    assert!(h.compact_to(&dest.0,LastPerBranch(1)).is_err());
    assert_eq!(fs::read(&dest.0)?,before);
    let archive = Archive::open(&dest.0)?;
    assert_eq!(archive.unique_tables(),3);
    assert!(archive.history().unwrap().as_of(5)?.merge.is_some());
    archive.restore_to(&output.0)?;
    assert!(archive.restore_to(&output.0).is_err());
    assert_eq!(fs::read(&output.0)?,original);
    Ok(())
}

#[test]
fn selective_history_has_no_fake_lineage() -> io::Result<()> {
    let h = History::decode(&fixture())?;
    assert!(h.compact(LastPerBranch(0)).is_err());
    assert!(h.compact(LastPerBranch(257)).is_err());
    let a = Archive::decode(&h.compact(LastPerBranch(1))?)?;
    assert_eq!(a.unique_tables(),1);
    assert!(a.history().is_none());
    assert_eq!(a.checkpoints().iter().map(|p| p.generation).collect::<Vec<_>>(),[4,5]);
    assert!(a.read(h.as_of(1)?.id,42).is_err());
    assert_eq!(a.read(h.as_of(4)?.id,42)?,h.read(h.as_of(4)?.id,42)?);
    let out = path("no-restore");
    assert!(a.restore_to(&out.0).is_err());
    assert!(!out.0.exists());
    let two = Archive::decode(&h.compact(LastPerBranch(2))?)?;
    assert_eq!(two.checkpoints().len(),4);
    Ok(())
}

#[test]
fn malformed_archives_and_empty_history() -> io::Result<()> {
    for mode in [All,LastPerBranch(1)] {
        let empty = History::decode(b"MORPH008")?;
        assert_eq!(Archive::decode(&empty.compact(mode)?)?.source_head(),None);
        let h = History::decode(&fixture())?;
        let data = h.compact(mode)?;
        for i in 0..data.len() {
            assert!(Archive::decode(&data[..i]).is_err());
        }
        for offset in [0,10,42,46,78,82] {
            let mut bad = data.clone();
            bad[offset] ^= 128;
            let end = bad.len()-32;
            let checksum = Sha256::new().chain_update(b"MORPH:ARCHIVE:v1\0")
                .chain_update(&bad[..end]).finalize();
            bad[end..].copy_from_slice(&checksum);
            assert!(Archive::decode(&bad).is_err());
        }
    }
    Ok(())
}

#[test]
fn deleted_payload_excluded_and_layouts_distinct() -> io::Result<()> {
    let p = path("drop-old");
    let mut store = Store::create(&p.0)?;
    let t = Table {
        fields: (1..=2).map(|id| Field {
            id, name: format!("f{id}"), kind: Kind::I64, nullable: false,
        }).collect(),
        rows: vec![vec![Value::I64(1),Value::I64(2)]],
    };
    let a = store.commit(None,&[Put(7,&t,&[vec![0,1]])])?;
    let b = store.commit(Some(a),&[Put(7,&t,&[vec![0],vec![1]])])?;
    store.commit(Some(b),&[Delete(7)])?;
    let full = Archive::decode(&store.history().compact(All)?)?;
    assert_eq!(full.unique_tables(),2);
    let last = Archive::decode(&store.history().compact(LastPerBranch(1))?)?;
    assert_eq!(last.unique_tables(),0);
    assert_eq!(last.checkpoints()[0].objects().count(),0);
    Ok(())
}

#[test]
fn independent_archive_vectors() -> io::Result<()> {
    let hex = include_str!("memory.hex").trim();
    let bytes: Vec<_> = (0..hex.len()).step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let h = History::decode(&bytes)?;
    let vectors: Vec<_> = include_str!("compaction.hex").lines().collect();
    assert_eq!(vectors.len(),2);
    for (i,mode) in [All,LastPerBranch(1)].into_iter().enumerate() {
        let data = h.compact(mode)?;
        assert_eq!(data.iter().map(|x| format!("{x:02x}")).collect::<String>(),vectors[i]);
        let a = Archive::decode(&data)?;
        assert_eq!(a.read(h.head().unwrap(),7)?,h.read(h.head().unwrap(),7)?);
    }
    Ok(())
}
