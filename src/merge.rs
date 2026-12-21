//! Three-way reconciliation of one keyed table in a MORPH009 history.
use crate::identity::Id;
use crate::memory::{Change, History, Snapshot, Store};
use crate::structure::{Kind, Table, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Error, ErrorKind};

fn bad(reason: &'static str) -> Error {
    Error::new(ErrorKind::InvalidData, reason)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Side { Target = 0, Source = 1 }

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Conflict {
    pub row: i64,
    /// None means a whole-row conflict (insert/insert or delete/update).
    pub field: Option<u32>,
}

#[derive(Debug)]
pub struct MergeRecord {
    pub object: u64,
    pub key: u32,
    pub source: Id,
    pub base: Id,
    pub decisions: BTreeMap<Conflict, Side>,
}

#[derive(Debug)]
pub struct MergePlan {
    target: Id,
    record: MergeRecord,
    conflicts: Vec<Conflict>,
}

impl MergePlan {
    pub fn conflicts(&self) -> &[Conflict] { &self.conflicts }
    pub fn target(&self) -> Id { self.target }
    pub fn record(&self) -> &MergeRecord { &self.record }

    pub fn resolve(&mut self, conflict: Conflict, choice: Side) -> io::Result<()> {
        if self.conflicts.binary_search(&conflict).is_err() {
            return Err(bad("unknown conflict"));
        }
        self.record.decisions.insert(conflict, choice);
        Ok(())
    }
}

fn snapshot(h: &History, id: Id) -> io::Result<&Snapshot> {
    h.snapshots().iter().find(|s| s.id == id).ok_or_else(|| bad("unknown snapshot"))
}

// Only follow second parents for the table that was actually merged.
fn ancestors(h: &History, object: u64, id: Id) -> BTreeSet<Id> {
    let mut result = BTreeSet::from([id]);
    for s in h.snapshots().iter().rev() {
        if result.contains(&s.id) {
            if s.generation > 1 { result.insert(s.parent); }
            if let Some(m) = &s.merge {
                if m.object == object { result.insert(m.source); }
            }
        }
    }
    result
}

impl History {
    pub fn merge_base(&self, object: u64, target: Id, source: Id) -> io::Result<Id> {
        snapshot(self, target)?;
        snapshot(self, source)?;
        let left = ancestors(self, object, target);
        let right = ancestors(self, object, source);
        let common: Vec<_> = self.snapshots().iter().rev()
            .filter(|s| left.contains(&s.id) && right.contains(&s.id)).collect();
        let base = common.first().ok_or_else(|| bad("no common ancestor"))?.id;
        let older = ancestors(self, object, base);
        if common.iter().any(|s| !older.contains(&s.id)) {
            return Err(bad("multiple incomparable merge bases"));
        }
        Ok(base)
    }

    pub fn plan_merge(&self, target: &str, source: &str, object: u64, key: u32)
        -> io::Result<MergePlan>
    {
        let target = self.branch_head(target).ok_or_else(|| bad("unknown target"))?;
        let source = self.branch_head(source).ok_or_else(|| bad("unknown source"))?;
        let base = self.merge_base(object, target, source)?;
        let record = MergeRecord { object, key, source, base, decisions: BTreeMap::new() };
        let (_, conflicts) = compute(self, target, &record)?;
        Ok(MergePlan { target, record, conflicts })
    }

    pub fn preview_merge(&self, plan: &MergePlan) -> io::Result<Table> {
        replay(self, plan.target, &plan.record)
    }
}

impl Store {
    /// Recheck both heads and every choice before writing a single merge frame.
    pub fn commit_merge(&mut self, plan: &MergePlan) -> io::Result<Id> {
        let merged = self.history().preview_merge(plan)?;
        let name = snapshot(self.history(), plan.target)?.branch.clone();
        let groups = [ (0..merged.fields.len()).collect() ];
        self.append_merge(&name, plan.target,
            &[Change::Put(plan.record.object, &merged, &groups)], &plan.record)
    }
}

type Rows = BTreeMap<i64, Vec<Value>>;

fn keyed(table: Table, column: usize) -> io::Result<(Rows, Vec<i64>)> {
    let mut map = Rows::new();
    let mut order = Vec::new();
    for row in table.rows {
        let Value::I64(id) = row[column] else { return Err(bad("invalid merge key")) };
        if map.insert(id, row).is_some() { return Err(bad("duplicate merge key")); }
        order.push(id);
    }
    Ok((map, order))
}

fn compute(h: &History, target: Id, m: &MergeRecord) -> io::Result<(Table, Vec<Conflict>)> {
    let t = snapshot(h, target)?;
    let s = snapshot(h, m.source)?;
    if !h.is_branched() || t.branch == s.branch || h.branch_head(&t.branch) != Some(target)
        || h.branch_head(&s.branch) != Some(m.source)
        || h.merge_base(m.object, target, m.source)? != m.base || m.base == m.source {
        return Err(bad("stale heads, invalid base or source already integrated"));
    }
    let a = h.read(m.base, m.object)?;
    let l = h.read(target, m.object)?;
    let r = h.read(m.source, m.object)?;
    if a.fields != l.fields || a.fields != r.fields { return Err(bad("schema mismatch")); }
    let fields = a.fields.clone();
    let column = fields.iter().position(|f| f.id == m.key && f.kind == Kind::I64 && !f.nullable)
        .ok_or_else(|| bad("expected a required I64 key"))?;
    let (base, _) = keyed(a, column)?;
    let (left, mut order) = keyed(l, column)?;
    let (right, extra) = keyed(r, column)?;
    order.extend(extra.into_iter().filter(|id| !left.contains_key(id)));
    let mut conflicts = Vec::new();
    let mut choose_source = |c: Conflict| {
        conflicts.push(c);
        m.decisions.get(&c) == Some(&Side::Source)
    };
    let mut rows = Vec::new();
    for id in order {
        let (a, l, r) = (base.get(&id), left.get(&id), right.get(&id));
        let selected = if l == r || r == a { l }
        else if l == a { r }
        else if let (Some(original), Some(x), Some(y)) = (a,l,r) {
            let mut row = x.clone();
            for (i, field) in fields.iter().enumerate() {
                if x[i] != y[i] && y[i] != original[i] &&
                    (x[i] == original[i] || choose_source(Conflict { row: id, field: Some(field.id) })) {
                    row[i] = y[i].clone();
                }
            }
            rows.push(row);
            continue;
        } else if choose_source(Conflict { row: id, field: None }) { r } else { l };
        if let Some(row) = selected { rows.push(row.clone()); }
    }
    conflicts.sort_unstable();
    Ok((Table { fields, rows }, conflicts))
}

pub(crate) fn replay(h: &History, target: Id, m: &MergeRecord) -> io::Result<Table> {
    let (table, conflicts) = compute(h, target, m)?;
    if !conflicts.iter().eq(m.decisions.keys()) {
        return Err(bad("unresolved or unexpected conflicts"));
    }
    Ok(table)
}
