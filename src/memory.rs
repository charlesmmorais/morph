//! MORPH008: bounded append-only history. See spec/MEMORY.md.
use crate::identity::{self, Id, LogicalProfile};
use crate::structure::{self, Table};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::ops::Range;
use std::path::Path;

const MAGIC: &[u8] = b"MORPH008";
const LIMIT: usize = 64 * 1024 * 1024;
const MAX_OBJECTS: usize = 1024;
const MAX_SNAPSHOTS: usize = 256;
const ZERO: Id = [0; 32];

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Memory history or limit exceeded")
}

fn msid(body: &[u8]) -> Id {
    let mut h = Sha256::new();
    h.update(b"MORPH:MSID:v1\0");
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
    pub parent: Id,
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
    bytes: Vec<u8>,
    snapshots: Vec<Snapshot>,
    used: BTreeSet<u64>,
}

impl History {
    pub fn snapshots(&self) -> &[Snapshot] {
        &self.snapshots
    }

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
        if bytes.len() > LIMIT || !bytes.starts_with(MAGIC) {
            return Err(bad());
        }
        let mut h = Self { bytes: MAGIC.to_vec(), snapshots: vec![], used: BTreeSet::new() };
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
        if msid(body) != id {
            return Err(bad());
        }
        let generation = u64::from_le_bytes(fixed(&mut body)?);
        let parent: Id = fixed(&mut body)?;
        let count = number(&mut body)?;
        if generation != self.snapshots.len() as u64 + 1 || parent != self.head().unwrap_or(ZERO)
            || !(1..=MAX_OBJECTS).contains(&count) {
            return Err(bad());
        }
        let mut objects = self.snapshots.last().map(|s| s.objects.clone()).unwrap_or_default();
        let mut last = 0;
        for _ in 0..count {
            let key = u64::from_le_bytes(fixed(&mut body)?);
            if key <= last {
                return Err(bad());
            }
            last = key;
            match fixed::<1>(&mut body)?[0] {
                0 => { objects.remove(&key).ok_or_else(bad)?; }
                1 => {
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
                    objects.insert(key, Segment { mlid, mpid, range: start..start + size });
                }
                _ => return Err(bad()),
            }
        }
        if !body.is_empty() || objects.len() > MAX_OBJECTS {
            return Err(bad());
        }
        Ok((Snapshot { generation, parent, id, objects }, len + 36))
    }
}

pub enum Change<'a> {
    Put(u64, &'a Table, &'a [Vec<usize>]),
    Delete(u64),
}

fn frame(h: &History, changes: &[Change<'_>]) -> io::Result<Vec<u8>> {
    if !(1..=MAX_OBJECTS).contains(&changes.len()) || h.snapshots.len() >= MAX_SNAPSHOTS {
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
    out.extend(h.head().unwrap_or(ZERO));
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
                out.push(1);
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
    let id = msid(&out[4..]);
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
        let mut file = OpenOptions::new().create_new(true).read(true).write(true).open(path)?;
        file.try_lock()?;
        file.write_all(MAGIC)?;
        file.sync_all()?;
        Ok(Self { file, history: History::decode(MAGIC)?, failed: false })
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

    /// Pass None for genesis. An I/O failure leaves commit outcome uncertain.
    pub fn commit(&mut self, expected: Option<Id>, changes: &[Change<'_>]) -> io::Result<Id> {
        if self.failed || expected != self.history.head()
            || self.file.metadata()?.len() != self.history.valid_len() as u64 {
            return Err(io::Error::other("reopen and verify Memory head"));
        }
        let bytes = frame(&self.history, changes)?;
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
