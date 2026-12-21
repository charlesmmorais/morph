//! Linear and branched histories. See spec/MEMORY.md and spec/BRANCHES.md.
use crate::identity::{self, Id, LogicalProfile};
use crate::merge::{self, Conflict, MergeRecord, Side};
use crate::structure::{self, Table};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::ops::Range;
use std::path::Path;

const MAGIC: &[u8] = b"MORPH008";
const BRANCHED: &[u8] = b"MORPH009";
const MAIN: &str = "main";

pub(crate) fn valid_name(name: &str) -> bool {
    (1..=63).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub(crate) const LIMIT: usize = 64 * 1024 * 1024;
pub(crate) const MAX_OBJECTS: usize = 1024;
pub(crate) const MAX_SNAPSHOTS: usize = 256;
const ZERO: Id = [0; 32];

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Memory history or limit exceeded")
}

fn msid(body: &[u8], branched: bool) -> Id {
    let mut h = Sha256::new();
    h.update(if branched { b"MORPH:MSID:v2\0" } else { b"MORPH:MSID:v1\0" });
    h.update(body);
    h.finalize().into()
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    let (bytes, rest) = input.split_at_checked(n).ok_or_else(bad)?;
    *input = rest;
    Ok(bytes)
}

fn fixed<const N: usize>(input: &mut &[u8]) -> io::Result<[u8; N]> {
    take(input, N)?.try_into().map_err(|_| bad())
}

fn number(input: &mut &[u8]) -> io::Result<usize> {
    Ok(u32::from_le_bytes(fixed(input)?) as usize)
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub mlid: Id,
    pub mpid: Id,
    pub range: Range<usize>,
}

#[derive(Debug)]
pub struct Snapshot {
    pub generation: u64,
    /// Logical ancestor, which can differ from the preceding file record.
    pub parent: Id,
    pub branch: String,
    pub merge: Option<MergeRecord>,
    pub id: Id,
    objects: BTreeMap<u64, Segment>,
}

impl Snapshot {
    pub fn objects(&self) -> &BTreeMap<u64, Segment> {
        &self.objects
    }
}

#[derive(Debug)]
pub struct History {
    pub(crate) bytes: Vec<u8>,
    snapshots: Vec<Snapshot>,
    used: BTreeSet<u64>,
}

impl History {
    pub fn snapshots(&self) -> &[Snapshot] {
        &self.snapshots
    }

    pub fn is_branched(&self) -> bool {
        self.bytes.starts_with(BRANCHED)
    }

    /// Latest snapshot on this named branch at or before a global generation.
    /// Reject unknown cutoffs and queries before the branch was created.
    pub fn branch_as_of(&self, name: &str, generation: u64) -> io::Result<&Snapshot> {
        if generation == 0 || generation > self.snapshots.len() as u64 {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        self.snapshots[..generation as usize].iter().rev().find(|s| s.branch == name)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }

    pub fn branch_head(&self, name: &str) -> Option<Id> {
        self.snapshots.iter().rev().find(|s| s.branch == name).map(|s| s.id)
    }

    /// Physical log tip across ALL branches. Use branch_head for scoped writes.
    pub fn head(&self) -> Option<Id> {
        self.snapshots.last().map(|s| s.id)
    }

    /// Length of the complete, verified prefix, including the file magic.
    pub fn valid_len(&self) -> usize {
        self.bytes.len()
    }

    pub fn read(&self, snapshot: Id, object: u64) -> io::Result<Table> {
        let segment = self.snapshots.iter().find(|s| s.id == snapshot)
            .and_then(|s| s.objects.get(&object))
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        structure::project(Cursor::new(&self.bytes[segment.range.clone()]), &[])
    }

    /// Recover only the contiguous valid prefix. Never modify the original.
    /// Compare valid_len() with the input length and check a trusted head.
    pub fn recover(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > LIMIT || !(bytes.starts_with(MAGIC) || bytes.starts_with(BRANCHED)) {
            return Err(bad());
        }
        let mut h = Self { bytes: bytes[..MAGIC.len()].to_vec(), snapshots: vec![], used: BTreeSet::new() };
        while h.valid_len() < bytes.len() {
            let tail = &bytes[h.valid_len()..];
            let Ok((next, size)) = h.parse(tail) else { break };
            h.install(next, &tail[..size]);
        }
        Ok(h)
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let h = Self::recover(bytes)?;
        if h.valid_len() != bytes.len() {
            return Err(bad());
        }
        Ok(h)
    }

    fn install(&mut self, snapshot: Snapshot, frame: &[u8]) {
        self.used.extend(snapshot.objects.keys().copied());
        self.bytes.extend_from_slice(frame);
        self.snapshots.push(snapshot);
    }

    // Parse into a private candidate. No partial edit can reach a reader.
    fn parse(&self, mut input: &[u8]) -> io::Result<(Snapshot, usize)> {
        if self.snapshots.len() >= MAX_SNAPSHOTS {
            return Err(bad());
        }
        let len = number(&mut input)?;
        let mut body = take(&mut input, len)?;
        let id: Id = fixed(&mut input)?;
        if msid(body, self.is_branched()) != id {
            return Err(bad());
        }
        let generation = u64::from_le_bytes(fixed(&mut body)?);
        let parent: Id = fixed(&mut body)?;
        let branch = if self.is_branched() {
            let previous: Id = fixed(&mut body)?;
            let n = fixed::<1>(&mut body)?[0] as usize;
            let name = std::str::from_utf8(take(&mut body, n)?).map_err(|_| bad())?;
            if previous != self.head().unwrap_or(ZERO) || !valid_name(name) {
                return Err(bad());
            }
            name.to_owned()
        } else {
            MAIN.to_owned()
        };
        let count = number(&mut body)?;
        if generation != self.snapshots.len() as u64 + 1 || count > MAX_OBJECTS {
            return Err(bad());
        }
        let base = if self.snapshots.is_empty() {
            if parent != ZERO || branch != MAIN || count == 0 {
                return Err(bad());
            }
            None
        } else {
            let source = self.snapshots.iter().find(|s| s.id == parent).ok_or_else(bad)?;
            match self.branch_head(&branch) {
                // A fork must introduce a fresh name with no edits.
                None if self.is_branched() && count == 0 => {}
                Some(tip) if count > 0 && parent == tip => {}
                _ => return Err(bad()),
            }
            Some(source)
        };
        let mut objects = base.map(|s| s.objects.clone()).unwrap_or_default();
        let mut merge = None;
        let mut last = 0;
        for _ in 0..count {
            let key = u64::from_le_bytes(fixed(&mut body)?);
            if key <= last {
                return Err(bad());
            }
            last = key;
            match fixed::<1>(&mut body)?[0] {
                0 => { objects.remove(&key).ok_or_else(bad)?; }
                tag @ (1 | 2) => {
                    if tag == 2 {
                        if count != 1 || !self.is_branched() { return Err(bad()); }
                        merge = Some(read_merge(&mut body, key)?);
                    }
                    if !objects.contains_key(&key) && self.used.contains(&key) {
                        return Err(bad());
                    }
                    if number(&mut body)? != Table::PROFILE_ID as usize
                        || number(&mut body)? != Table::CANONICAL_VERSION as usize {
                        return Err(bad());
                    }
                    let mlid = fixed(&mut body)?;
                    let mpid = fixed(&mut body)?;
                    let size = number(&mut body)?;
                    let start = self.valid_len() + 4 + len - body.len();
                    let data = take(&mut body, size)?;
                    if !identity::verify_table(Cursor::new(data), mlid, mpid)? {
                        return Err(bad());
                    }
                    if let Some(record) = &merge {
                        let expected = merge::replay(self, parent, record)?;
                        if identity::logical_id(&expected)? != mlid { return Err(bad()); }
                    }
                    objects.insert(key, Segment { mlid, mpid, range: start..start + size });
                }
                _ => return Err(bad()),
            }
        }
        if !body.is_empty() || objects.len() > MAX_OBJECTS {
            return Err(bad());
        }
        Ok((Snapshot { generation, parent, branch, id, objects, merge }, len + 36))
    }
}

pub enum Change<'a> {
    Put(u64, &'a Table, &'a [Vec<usize>]),
    Delete(u64),
}

fn read_merge(body: &mut &[u8], object: u64) -> io::Result<MergeRecord> {
    let source = fixed(body)?;
    let base = fixed(body)?;
    let key = u32::from_le_bytes(fixed(body)?);
    let count = number(body)?;
    if count > 1_000_000 || count > body.len() / 13 { return Err(bad()); }
    let mut decisions = BTreeMap::new();
    for _ in 0..count {
        let row = i64::from_le_bytes(fixed(body)?);
        let field = u32::from_le_bytes(fixed(body)?);
        let c = Conflict { row, field: (field != 0).then_some(field) };
        let choice = match fixed::<1>(body)?[0] {
            0 => Side::Target,
            1 => Side::Source,
            _ => return Err(bad()),
        };
        if decisions.last_key_value().is_some_and(|(last, _)| *last >= c) {
            return Err(bad());
        }
        decisions.insert(c, choice);
    }
    Ok(MergeRecord { object, key, source, base, decisions })
}

fn frame(h: &History, name: &str, parent: Id, changes: &[Change<'_>], merge: Option<&MergeRecord>) -> io::Result<Vec<u8>> {
    if changes.len() > MAX_OBJECTS || h.snapshots.len() >= MAX_SNAPSHOTS
        || !valid_name(name) || (!h.is_branched() && name != MAIN) {
        return Err(bad());
    }
    let mut sorted = BTreeMap::new();
    for change in changes {
        let key = match change { Change::Put(k, ..) | Change::Delete(k) => *k };
        if key == 0 || sorted.insert(key, change).is_some() {
            return Err(bad());
        }
    }
    let mut out = vec![0; 4];
    out.extend((h.snapshots.len() as u64 + 1).to_le_bytes());
    out.extend(parent);
    if h.is_branched() {
        out.extend(h.head().unwrap_or(ZERO));
        out.push(name.len() as u8);
        out.extend(name.as_bytes());
    }
    out.extend((sorted.len() as u32).to_le_bytes());
    for (key, change) in sorted {
        out.extend(key.to_le_bytes());
        match change {
            Change::Delete(_) => out.push(0),
            Change::Put(_, table, groups) => {
                let mut data = Vec::new();
                structure::write(&mut data, table, groups)?;
                if h.valid_len() + out.len() + 77 + data.len() + 32 > LIMIT {
                    return Err(bad());
                }
                if let Some(m) = merge {
                    if m.object != key || changes.len() != 1 { return Err(bad()); }
                    out.push(2);
                    out.extend(m.source);
                    out.extend(m.base);
                    out.extend(m.key.to_le_bytes());
                    out.extend((m.decisions.len() as u32).to_le_bytes());
                    for (conflict, side) in &m.decisions {
                        out.extend(conflict.row.to_le_bytes());
                        out.extend(conflict.field.unwrap_or(0).to_le_bytes());
                        out.push(*side as u8);
                    }
                } else {
                    out.push(1);
                }
                out.extend(Table::PROFILE_ID.to_le_bytes());
                out.extend(Table::CANONICAL_VERSION.to_le_bytes());
                out.extend(identity::logical_id(*table)?);
                out.extend(identity::physical_id(&data[..])?);
                out.extend((data.len() as u32).to_le_bytes());
                out.extend(data);
            }
        }
    }
    if h.valid_len() + out.len() + 32 > LIMIT {
        return Err(bad());
    }
    let len = (out.len() - 4) as u32;
    out[..4].copy_from_slice(&len.to_le_bytes());
    let id = msid(&out[4..], h.is_branched());
    out.extend(id);
    Ok(out)
}

/// Exclusive cooperative file lock for the lifetime of the handle.
pub struct Store {
    file: File,
    history: History,
    failed: bool,
}

impl Store {
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::initialize(path, MAGIC)
    }

    /// Create a new MORPH009 file. The first commit must be on main.
    pub fn create_branched(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::initialize(path, BRANCHED)
    }

    fn initialize(path: impl AsRef<Path>, magic: &[u8]) -> io::Result<Self> {
        let mut file = OpenOptions::new().create_new(true).read(true).write(true).open(path)?;
        file.try_lock()?;
        file.write_all(magic)?;
        file.sync_all()?;
        Ok(Self { file, history: History::decode(magic)?, failed: false })
    }

    /// Strict reopen. A damaged tail requires explicit offline recovery.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.try_lock()?;
        let mut data = Vec::new();
        (&mut file).take(LIMIT as u64 + 1).read_to_end(&mut data)?;
        Ok(Self { file, history: History::decode(&data)?, failed: false })
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    /// Commit to main using its expected branch head. Pass None for genesis. An I/O failure leaves commit outcome uncertain.
    pub fn commit(&mut self, expected: Option<Id>, changes: &[Change<'_>]) -> io::Result<Id> {
        self.commit_on(MAIN, expected, changes)
    }

    /// Persist a new named branch at any verified snapshot, including an older one.
    pub fn fork(&mut self, name: &str, base: Id) -> io::Result<Id> {
        if !self.history.is_branched() || name == MAIN || self.history.branch_head(name).is_some() {
            return Err(bad());
        }
        self.append(name, base, &[], None)
    }

    pub fn commit_on(&mut self, name: &str, expected: Option<Id>, changes: &[Change<'_>])
        -> io::Result<Id>
    {
        if changes.is_empty() || expected != self.history.branch_head(name)
            || (expected.is_none() && name != MAIN) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "missing branch, stale head or empty commit"));
        }
        self.append(name, expected.unwrap_or(ZERO), changes, None)
    }

    pub(crate) fn append_merge(&mut self, name: &str, parent: Id, changes: &[Change<'_>],
                               record: &MergeRecord) -> io::Result<Id> {
        self.append(name, parent, changes, Some(record))
    }

    fn append(&mut self, name: &str, parent: Id, changes: &[Change<'_>], merge: Option<&MergeRecord>) -> io::Result<Id> {
        if self.failed
            || self.file.metadata()?.len() != self.history.valid_len() as u64 {
            return Err(io::Error::other("reopen and verify Memory head"));
        }
        let bytes = frame(&self.history, name, parent, changes, merge)?;
        let (snapshot, _) = self.history.parse(&bytes)?;
        let id = snapshot.id;
        let (data, marker) = bytes.split_at(bytes.len() - 32);
        self.failed = true;
        self.file.write_all(data)?;
        self.file.sync_all()?;
        self.file.write_all(marker)?;
        self.file.sync_all()?;
        self.history.install(snapshot, &bytes);
        self.failed = false;
        Ok(id)
    }
}
