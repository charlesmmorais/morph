//! EXP-004: deterministic file sizes, no timing claims.
use morph_format::compaction::{Archive, Retention::*};
use morph_format::memory::{Change::Put, Store};
use morph_format::structure::{Field, Kind, Table, Value::I64};
use std::{fs, io, path::Path};

fn table(offset: i64) -> Table {
    Table {
        fields: vec![Field { id: 1, name: "count".into(), kind: Kind::I64, nullable: false }],
        rows: (0..10000).map(|i| vec![I64(i + offset)]).collect(),
    }
}

pub fn measure(dir: &Path) -> io::Result<String> {
    let mut csv = String::from("case,source_bytes,all_bytes,last_bytes,unique_all,unique_last\n");
    for (name, period) in [("constant",1),("alternating",2),("unique",8),("branches",2)] {
        let path = dir.join(format!("{name}.morph"));
        let branched = name == "branches";
        let mut s = if branched { Store::create_branched(&path)? } else { Store::create(&path)? };
        for i in 0..8 {
            if branched && i == 4 {
                s.fork("case",s.history().as_of(2)?.id)?;
            }
            let target = if branched && i >= 4 { "case" } else { "main" };
            let tip = s.history().branch_head(target);
            s.commit_on(target,tip,&[Put(42,&table(i % period),&[vec![0]])])?;
        }
        let mut sizes = vec![];
        let mut counts = vec![];
        for (suffix, policy) in [("all", All), ("last", LastPerBranch(1))] {
            let dst = dir.join(format!("{name}-{suffix}.archive"));
            s.history().compact_to(&dst, policy)?;
            let archive = Archive::open(&dst)?;
            sizes.push(fs::metadata(&dst)?.len());
            counts.push(archive.unique_tables());
            assert_eq!(archive.source_head(),s.history().head());
            for snap in s.history().snapshots() {
                if policy == All || s.history().branch_head(&snap.branch) == Some(snap.id) {
                    assert_eq!(archive.read(snap.id,42)?,s.history().read(snap.id,42)?);
                }
            }
        }
        csv.push_str(&format!("{name},{},{},{},{},{}\n",fs::metadata(path)?.len(),
                              sizes[0],sizes[1],counts[0],counts[1]));
    }
    Ok(csv)
}

#[allow(dead_code)]
fn main() -> io::Result<()> {
    let dir = std::env::args_os().nth(1).expect("provide a new directory");
    fs::create_dir(&dir)?;
    print!("{}",measure(Path::new(&dir))?);
    Ok(())
}
