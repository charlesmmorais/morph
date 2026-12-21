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
use morph_format::merge::{Conflict,Side};
use morph_format::identity::{Id,logical_id};
use morph_format::structure::Value::I64;

fn table(rows: &[[i64;3]]) -> Table {
    Table {
        fields: [10,20,30].into_iter().map(|id| Field {
            id, name: format!("f{id}"), kind: Kind::I64, nullable:false,
        }).collect(),
        rows: rows.iter().map(|r| r.iter().copied().map(I64).collect()).collect(),
    }
}

fn put(s: &mut Store, name: &str, rows: &[[i64;3]]) -> io::Result<Id> {
    s.commit_on(name,s.history().branch_head(name),&[Put(42,&table(rows),&[vec![0],vec![1,2]])])
}

#[test]
fn independent_fields_repeated_merge_and_per_object_ancestry() -> io::Result<()> {
    let p = path("merge-clean");
    let mut s = Store::create_branched(&p.0)?;
    let t = table(&[[7,100,5]]);
    let base = s.commit(None,&[Put(42,&t,&[vec![0,1,2]]),Put(43,&t,&[vec![0,1,2]])])?;
    s.fork("case",base)?;
    let left = put(&mut s,"main",&[[7,120,5]])?;
    let right = put(&mut s,"case",&[[7,100,8]])?;
    let plan = s.history().plan_merge("main","case",42,10)?;
    assert_eq!(plan.record().base,base);
    assert!(plan.conflicts().is_empty());
    let expected = table(&[[7,120,8]]);
    assert_eq!(s.history().preview_merge(&plan)?,expected);
    let result = s.commit_merge(&plan)?;
    assert!(s.commit_merge(&plan).is_err());
    assert!(s.history().plan_merge("main","case",42,10).is_err());
    assert_eq!(s.history().merge_base(43,result,right)?,base);
    let newer = put(&mut s,"case",&[[7,100,9]])?;
    let plan = s.history().plan_merge("main","case",42,10)?;
    assert_eq!(plan.record().base,right);
    assert_eq!(s.history().preview_merge(&plan)?,table(&[[7,120,9]]));
    s.commit_merge(&plan)?;
    drop(s);
    let s = Store::open(&p.0)?;
    let h = s.history();
    let saved = h.as_of(5)?;
    assert_eq!(saved.parent,left);
    assert_eq!(saved.merge.as_ref().unwrap().source,right);
    assert_eq!(saved.objects()[&42].mlid,logical_id(&expected)?);
    assert_eq!(h.read(result,42)?,expected);
    assert_eq!(h.read(right,42)?,table(&[[7,100,8]]));
    assert_eq!(h.branch_head("case"),Some(newer));
    assert_eq!(h.read(h.head().unwrap(),42)?,table(&[[7,120,9]]));
    Ok(())
}

#[test]
fn explicit_choices_and_verified_replay() -> io::Result<()> {
    let p = path("merge-conflicts");
    let mut s = Store::create_branched(&p.0)?;
    let base = put(&mut s,"main",&[[1,10,0],[2,20,0],[4,40,0],[5,50,0]])?;
    s.fork("case",base)?;
    put(&mut s,"main",&[[1,11,0],[3,30,0],[4,40,0],[5,50,0]])?;
    let src = put(&mut s,"case",&[[1,12,9],[2,21,0],[3,33,0],[5,50,0],[6,60,0]])?;
    let mut plan = s.history().plan_merge("main","case",42,10)?;
    let conflicts = [Conflict{row:1,field:Some(20)},Conflict{row:2,field:None},
                     Conflict{row:3,field:None}];
    assert_eq!(plan.conflicts(),conflicts);
    let start = s.history().valid_len();
    assert!(plan.resolve(Conflict{row:99,field:None},Side::Target).is_err());
    plan.resolve(conflicts[0],Side::Target)?;
    plan.resolve(conflicts[1],Side::Source)?;
    assert!(s.commit_merge(&plan).is_err());
    assert_eq!(s.history().valid_len(),start);
    plan.resolve(conflicts[2],Side::Source)?;
    let merged = s.commit_merge(&plan)?;
    drop(s);
    let data = fs::read(&p.0)?;
    let h = History::decode(&data)?;
    assert_eq!(h.read(merged,42)?,table(&[[1,11,9],[3,33,0],[5,50,0],[2,21,0],[6,60,0]]));
    assert_eq!(h.as_of(5)?.merge.as_ref().unwrap().decisions.len(),3);
    // Frame prefix, generation, two links, name, count, object, tag.
    let meta = start + 4 + 8 + 64 + 1 + 4 + 4 + 8 + 1;
    for offset in [0,32,64,68,72,84] {
        let mut bad = data.clone();
        bad[meta+offset] ^= 1;
        let end = bad.len()-32;
        let hash = Sha256::new().chain_update(b"MORPH:MSID:v2\0")
            .chain_update(&bad[start+4..end]).finalize();
        bad[end..].copy_from_slice(&hash);
        assert!(History::decode(&bad).is_err(),"offset {offset}");
        assert_eq!(History::recover(&bad)?.head(),Some(src));
    }
    for cut in start..data.len() {
        assert_eq!(History::recover(&data[..cut])?.head(),Some(src));
    }
    Ok(())
}

#[test]
fn reject_stale_source_and_bad_keys() -> io::Result<()> {
    let p = path("merge-stale");
    let mut s = Store::create_branched(&p.0)?;
    let base = put(&mut s,"main",&[[1,0,0]])?;
    s.fork("case",base)?;
    let plan = s.history().plan_merge("main","case",42,10)?;
    put(&mut s,"case",&[[1,9,0]])?;
    assert!(s.commit_merge(&plan).is_err());
    for (name,id,key) in [("main",42,10),("absent",42,10),("case",42,99),("case",9,10)] {
        assert!(s.history().plan_merge("main",name,id,key).is_err());
    }
    put(&mut s,"case",&[[1,0,0],[1,1,1]])?;
    assert!(s.history().plan_merge("main","case",42,10).is_err());
    Ok(())
}

#[test]
fn independent_merge_bytes() -> io::Result<()> {
    let hex = include_str!("merge.hex").trim();
    let bytes: Vec<_> = (0..hex.len()).step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let h = History::decode(&bytes)?;
    let tip = h.as_of(5)?;
    assert_eq!(h.read(tip.id,42)?.rows[0][1],I64(80));
    let mark = tip.merge.as_ref().unwrap();
    assert_eq!(mark.source,h.as_of(4)?.id);
    let p = path("merge-vector");
    fs::write(&p.0,&bytes[..h.as_of(4)?.objects()[&42].range.end+32])?;
    let mut s = Store::open(&p.0)?;
    let mut plan = s.history().plan_merge("main","case",42,1)?;
    plan.resolve(Conflict { row:7, field:Some(2) },Side::Source)?;
    assert_eq!(s.commit_merge(&plan)?,tip.id);
    drop(s);
    assert_eq!(fs::read(&p.0)?,bytes);
    Ok(())
}

#[test]
fn reject_criss_cross_instead_of_picking_by_file_order() -> io::Result<()> {
    let p = path("merge-cross");
    let mut s = Store::create_branched(&p.0)?;
    let base = put(&mut s,"main",&[[1,0,0]])?;
    let a = s.fork("A",base)?;
    let b = s.fork("B",base)?;
    s.fork("C",a)?;
    s.fork("D",b)?;
    let c = s.history().plan_merge("C","B",42,10)?;
    s.commit_merge(&c)?;
    let d = s.history().plan_merge("D","A",42,10)?;
    s.commit_merge(&d)?;
    assert!(s.history().plan_merge("C","D",42,10).is_err());
    Ok(())
}
