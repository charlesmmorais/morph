//! Graph-only linear histories over the existing Memory durability protocol.
use super::{bad, Reader};
use crate::{identity::Id, memory::{Change, History, Store}, structure::{Field, Kind, Table, Value}};
use std::{collections::BTreeSet, io, path::Path};

fn fields() -> Vec<Field> {
    ["graph_mlid","MORPH012"].into_iter().enumerate().map(|(i,name)| Field {
        id: i as u32 + 1, name: name.into(), kind: Kind::Bytes, nullable: false,
    }).collect()
}

fn unpack(t: Table) -> io::Result<Reader> {
    if t.fields != fields() || t.rows.len() != 1 { return Err(bad()); }
    let [Value::Bytes(id), Value::Bytes(data)] = t.rows[0].as_slice() else { return Err(bad()); };
    Reader::open(data, id.as_slice().try_into().map_err(|_| bad())?)
}

/// Validate the whole pinned manifest, including objects unchanged since the parent.
fn check(h: &History, snapshot: Id, wanted: Option<u64>) -> io::Result<Option<Reader>> {
    if h.is_branched() { return Err(bad()); }
    let s = h.snapshots().iter().find(|s| s.id == snapshot).ok_or_else(bad)?;
    let ids = s.objects().keys().copied().collect();
    let mut found = None;
    for &id in s.objects().keys() {
        let reader = unpack(h.read(snapshot,id)?)?;
        reader.graph().validate_references(&ids)?;
        if wanted == Some(id) { found = Some(reader); }
    }
    Ok(found)
}

pub fn read_at(h: &History, snapshot: Id, object: u64) -> io::Result<Reader> {
    check(h,snapshot,Some(object))?.ok_or_else(bad)
}

pub enum Update<'a> { Put(u64, &'a Reader), Delete(u64) }

pub struct GraphStore(Store);
impl GraphStore {
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> { Ok(Self(Store::create(path)?)) }
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let store = Store::open(path)?;
        if store.history().is_branched() { return Err(bad()); }
        for s in store.history().snapshots() { check(store.history(),s.id,None)?; }
        Ok(Self(store))
    }
    pub fn history(&self) -> &History { self.0.history() }

    pub fn commit(&mut self, expected: Option<Id>, updates: &[Update<'_>]) -> io::Result<Id> {
        let h = self.history();
        if h.head() != expected || updates.is_empty() || updates.len() > crate::memory::MAX_OBJECTS {
            return Err(bad());
        }
        let mut ids: BTreeSet<_> = h.snapshots().last()
            .map(|s| s.objects().keys().copied().collect()).unwrap_or_default();
        let mut changed = BTreeSet::new();
        for u in updates {
            let id = match *u { Update::Put(id,_) | Update::Delete(id) => id };
            if id == 0 || !changed.insert(id) { return Err(bad()); }
            match u {
                Update::Delete(_) => if !ids.remove(&id) { return Err(bad()); },
                Update::Put(_,_) => { ids.insert(id); }
            }
        }
        if let Some(parent) = expected {
            for &id in ids.difference(&changed) {
                unpack(h.read(parent,id)?)?.graph().validate_references(&ids)?;
            }
        }
        let mut tables = Vec::new();
        let mut total = h.valid_len();
        for u in updates {
            if let Update::Put(id,reader) = u {
                reader.graph().validate_references(&ids)?;
                let bytes = reader.encode()?;
                total += bytes.len();
                if total > crate::memory::LIMIT { return Err(bad()); }
                let mlid = bytes[bytes.len()-32..].to_vec();
                tables.push((*id,Table { fields:fields(),
                    rows:vec![vec![Value::Bytes(mlid),Value::Bytes(bytes)]] }));
            }
        }
        let groups = [vec![0,1]];
        let mut changes: Vec<_> = tables.iter().map(|(id,t)| Change::Put(*id,t,&groups)).collect();
        for u in updates {
            if let Update::Delete(id) = u { changes.push(Change::Delete(*id)); }
        }
        self.0.commit(expected,&changes)
    }
}
