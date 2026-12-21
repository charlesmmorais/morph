//! MORPH010 read-only archives. Source files are never overwritten.
use crate::identity::{self, Id};
use crate::memory::{valid_name, History, Segment, LIMIT, MAX_OBJECTS, MAX_SNAPSHOTS};
use crate::structure::{self, Table};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: &[u8] = b"MORPH010";
const CAP: usize = 96 * 1024 * 1024;
const MAX_REFS: usize = MAX_SNAPSHOTS * MAX_OBJECTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retention {
    All,
    LastPerBranch(u16),
}

#[derive(Debug)]
pub struct Checkpoint {
    pub generation: u64,
    pub branch: String,
    pub source_id: Id,
    objects: BTreeMap<u64, usize>,
}

impl Checkpoint {
    pub fn objects(&self) -> impl Iterator<Item = u64> + '_ {
        self.objects.keys().copied()
    }
}

#[derive(Debug)]
pub struct Archive {
    mode: Retention,
    head: Option<Id>,
    history: Option<History>,
    points: Vec<Checkpoint>,
    dictionary: Vec<(Id, Vec<u8>)>,
}

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid MORPH010 archive or limit exceeded")
}

fn digest(data: &[u8]) -> Id {
    Sha256::new().chain_update(b"MORPH:ARCHIVE:v1\0").chain_update(data).finalize().into()
}

fn take<'a>(input: &mut &'a [u8], size: usize) -> io::Result<&'a [u8]> {
    let (bytes, tail) = input.split_at_checked(size).ok_or_else(bad)?;
    *input = tail;
    Ok(bytes)
}

fn fixed<const N: usize>(input: &mut &[u8]) -> io::Result<[u8; N]> {
    take(input, N)?.try_into().map_err(|_| bad())
}

fn number(input: &mut &[u8]) -> io::Result<usize> {
    Ok(u32::from_le_bytes(fixed(input)?) as usize)
}

fn block<'a>(input: &mut &'a [u8]) -> io::Result<&'a [u8]> {
    let n = number(input)?;
    take(input, n)
}

fn push_block(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

fn extend(raw: &mut Vec<u8>, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() > LIMIT - raw.len() { return Err(bad()); }
    raw.extend(bytes);
    Ok(())
}

impl History {
    /// Encode a verified history or the last N materialized snapshots on each branch.
    pub fn compact(&self, mode: Retention) -> io::Result<Vec<u8>> {
        let n = match mode {
            Retention::All => 0,
            Retention::LastPerBranch(n) if (1..=MAX_SNAPSHOTS).contains(&(n as usize)) => n,
            _ => return Err(bad()),
        };
        let mut counts = BTreeMap::new();
        let mut selected = Vec::new();
        let mut segments: BTreeMap<usize, &Segment> = BTreeMap::new();
        for snap in self.snapshots().iter().rev() {
            let count = counts.entry(&snap.branch).or_insert(0u16);
            if n != 0 && *count >= n { continue; }
            *count += 1;
            selected.push(snap);
            for seg in snap.objects().values() {
                segments.insert(seg.range.start, seg);
            }
        }
        let mut out = MAGIC.to_vec();
        out.extend(n.to_le_bytes());
        out.extend(self.head().unwrap_or_default());
        out.extend(0u32.to_le_bytes());
        let mut indexes = BTreeMap::new();
        let mut unique = BTreeMap::new();
        for (&start, seg) in &segments {
            let data = &self.bytes[seg.range.clone()];
            let index = if let Some(&(id, previous)) = unique.get(&seg.mpid) {
                if data != previous { return Err(bad()); }
                id
            } else {
                let id = unique.len() as u32;
                unique.insert(seg.mpid, (id, data));
                out.extend(seg.mlid);
                push_block(&mut out, data);
                id
            };
            indexes.insert(start, index);
        }
        out[42..46].copy_from_slice(&(unique.len() as u32).to_le_bytes());
        if n == 0 {
            // Keep every byte between table payloads, including merge decisions.
            out.extend((segments.len() as u32).to_le_bytes());
            let mut cursor = 0;
            for (start, seg) in segments {
                push_block(&mut out, &self.bytes[cursor..start]);
                out.extend(indexes[&start].to_le_bytes());
                cursor = seg.range.end;
            }
            push_block(&mut out, &self.bytes[cursor..]);
        } else {
            out.extend((selected.len() as u32).to_le_bytes());
            for s in selected.into_iter().rev() {
                out.extend(s.generation.to_le_bytes());
                out.extend(s.id);
                push_block(&mut out, s.branch.as_bytes());
                out.extend((s.objects().len() as u32).to_le_bytes());
                for (key, seg) in s.objects() {
                    out.extend(key.to_le_bytes());
                    out.extend(indexes[&seg.range.start].to_le_bytes());
                }
            }
        }
        if out.len() + 32 > CAP { return Err(bad()); }
        let checksum = digest(&out);
        out.extend(checksum);
        Ok(out)
    }

    /// Publish only after validating a read-back of the staged archive.
    pub fn compact_to(&self, path: impl AsRef<Path>, mode: Retention) -> io::Result<()> {
        publish(path.as_ref(), &self.compact(mode)?, |data| {
            let archive = Archive::decode(data)?;
            if archive.head != self.head() || archive.mode != mode { return Err(bad()); }
            if mode == Retention::All && archive.history().ok_or_else(bad)?.bytes != self.bytes {
                return Err(bad());
            }
            Ok(())
        })
    }
}

impl Archive {
    pub fn retention(&self) -> Retention { self.mode }
    pub fn source_head(&self) -> Option<Id> { self.head }
    pub fn history(&self) -> Option<&History> { self.history.as_ref() }
    pub fn checkpoints(&self) -> &[Checkpoint] { &self.points }
    pub fn unique_tables(&self) -> usize { self.dictionary.len() }

    pub fn read(&self, snapshot: Id, object: u64) -> io::Result<Table> {
        if let Some(h) = &self.history { return h.read(snapshot, object); }
        let id = self.points.iter().find(|p| p.source_id == snapshot)
            .and_then(|p| p.objects.get(&object))
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        structure::project(Cursor::new(&self.dictionary[*id].1), &[])
    }

    pub fn restore_to(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let h = self.history().ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported,
            "selective archives cannot restore a complete history"))?;
        publish(path.as_ref(), &h.bytes, |data| History::decode(data).map(|_| ()))
    }

    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut data = Vec::new();
        File::open(path)?.take(CAP as u64 + 1).read_to_end(&mut data)?;
        Self::decode(&data)
    }

    pub fn decode(data: &[u8]) -> io::Result<Self> {
        if !(82..=CAP).contains(&data.len()) { return Err(bad()); }
        let (mut input, checksum) = data.split_at(data.len()-32);
        if digest(input).as_slice() != checksum || take(&mut input, 8)? != MAGIC { return Err(bad()); }
        let n = u16::from_le_bytes(fixed(&mut input)?);
        if n as usize > MAX_SNAPSHOTS { return Err(bad()); }
        let raw_head: Id = fixed(&mut input)?;
        let head = (raw_head != [0;32]).then_some(raw_head);
        let size = number(&mut input)?;
        if size > MAX_REFS { return Err(bad()); }
        let mut dictionary = Vec::new();
        let mut unique = BTreeSet::new();
        let mut total = 0;
        for _ in 0..size {
            let mlid: Id = fixed(&mut input)?;
            let bytes = block(&mut input)?;
            total += bytes.len();
            if total > LIMIT || !unique.insert(identity::physical_id(bytes)?)
                || identity::logical_id(&structure::project(Cursor::new(bytes), &[])?)? != mlid {
                return Err(bad());
            }
            dictionary.push((mlid, bytes.to_vec()));
        }
        let mut used = BTreeSet::new();
        let count = number(&mut input)?;
        let mut points = Vec::new();
        let (mode, history) = if n == 0 {
            if count > MAX_REFS { return Err(bad()); }
            let mut raw = Vec::new();
            let mut ranges = BTreeSet::new();
            for _ in 0..count {
                extend(&mut raw, block(&mut input)?)?;
                let i = number(&mut input)?;
                let bytes = &dictionary.get(i).ok_or_else(bad)?.1;
                used.insert(i);
                ranges.insert((raw.len(), bytes.len()));
                extend(&mut raw, bytes)?;
            }
            extend(&mut raw, block(&mut input)?)?;
            let h = History::decode(&raw)?;
            let expected: BTreeSet<_> = h.snapshots().iter().flat_map(|s| s.objects().values())
                .map(|seg| (seg.range.start, seg.range.len())).collect();
            if h.head() != head || expected != ranges { return Err(bad()); }
            (Retention::All, Some(h))
        } else {
            if count > MAX_SNAPSHOTS { return Err(bad()); }
            let mut names = BTreeMap::new();
            let mut ids = BTreeSet::new();
            let mut last = 0;
            for _ in 0..count {
                let generation = u64::from_le_bytes(fixed(&mut input)?);
                let source_id: Id = fixed(&mut input)?;
                let branch = std::str::from_utf8(block(&mut input)?).map_err(|_| bad())?;
                let len = number(&mut input)?;
                if generation <= last || generation > MAX_SNAPSHOTS as u64
                    || source_id == [0;32] || !ids.insert(source_id) || !valid_name(branch)
                    || len > MAX_OBJECTS { return Err(bad()); }
                *names.entry(branch).or_insert(0u16) += 1;
                if names[branch] > n { return Err(bad()); }
                last = generation;
                let mut objects = BTreeMap::new();
                let mut prior = 0;
                for _ in 0..len {
                    let key = u64::from_le_bytes(fixed(&mut input)?);
                    let index = number(&mut input)?;
                    if key <= prior || index >= dictionary.len() { return Err(bad()); }
                    prior = key;
                    used.insert(index);
                    objects.insert(key, index);
                }
                points.push(Checkpoint { generation, source_id, branch: branch.to_owned(), objects });
            }
            if points.last().map(|p| p.source_id) != head || (count > 0 && !names.contains_key("main")) {
                return Err(bad());
            }
            (Retention::LastPerBranch(n), None)
        };
        if !input.is_empty() || used.len() != size { return Err(bad()); }
        Ok(Self { mode, head, history, points, dictionary })
    }
}

// A hard link publishes a complete, synced inode without replacing any destination.
fn publish(path: &Path, data: &[u8], verify: impl FnOnce(&[u8]) -> io::Result<()>) -> io::Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut options = OpenOptions::new();
    options.create_new(true).write(true).read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let (tmp, mut file) = loop {
        let tmp = dir.join(format!(".morph-{}-{}.part", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
        if tmp == path { continue; }
        match options.open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        let mut check = Vec::new();
        File::open(&tmp)?.take(data.len() as u64 + 1).read_to_end(&mut check)?;
        if check != data { return Err(bad()); }
        verify(&check)?;
        fs::hard_link(&tmp, path)?;
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_verification_failure_never_publishes() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("morph-verify-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir)?;
        let dst = dir.join("history.archive");
        let failure = publish(&dst,b"incomplete",|bytes| Archive::decode(bytes).map(|_|()));
        assert!(failure.is_err());
        assert!(!dst.exists());
        assert_eq!(fs::read_dir(&dir)?.count(),0);
        fs::remove_dir(dir)
    }
}
