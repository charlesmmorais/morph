//! Temporal views over verified MORPH008 histories. No storage changes.
use crate::memory::{History, Snapshot};
use crate::structure::{Field, Kind, Table, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Error, ErrorKind};

/// Field IDs, not positions. Times are signed application ticks.
#[derive(Clone, Copy, Debug)]
pub struct Validity {
    pub from: u32,
    pub until: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub generation: u64,
    pub valid_at: i64,
}

/// Rows retain all fields in schema order, including validity bounds.
#[derive(Debug, PartialEq, Eq)]
pub struct RowChange {
    pub key: i64,
    pub before: Option<Vec<Value>>,
    pub after: Option<Vec<Value>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Diff {
    pub fields: Vec<Field>,
    pub changes: Vec<RowChange>,
}

fn invalid(reason: &'static str) -> Error {
    Error::new(ErrorKind::InvalidData, reason)
}

fn column(fields: &[Field], id: u32, allow_null: bool) -> io::Result<usize> {
    fields.iter().position(|f| f.id == id && f.kind == Kind::I64 && (allow_null || !f.nullable))
        .ok_or_else(|| invalid("missing or incompatible temporal field"))
}

type Rows = BTreeMap<i64, Vec<Value>>;

// Validate the entire timeline, including intervals outside the selected tick.
fn index(table: Table, key: u32, filter: Option<(Validity, i64)>) -> io::Result<(Vec<Field>, Rows)> {
    let k = column(&table.fields, key, false)?;
    let bounds = if let Some((v, tick)) = filter {
        if v.from == v.until || v.from == key || v.until == key {
            return Err(invalid("key and validity fields must be distinct"));
        }
        Some((column(&table.fields, v.from, false)?, column(&table.fields, v.until, true)?, tick))
    } else {
        None
    };
    let mut rows = Rows::new();
    let mut periods = BTreeMap::new();
    for row in table.rows {
        let Value::I64(id) = row[k] else { return Err(invalid("invalid key")) };
        if let Some((start, end, tick)) = bounds {
            let Value::I64(from) = row[start] else { return Err(invalid("invalid start")) };
            let until = match row[end] {
                Value::Null => None,
                Value::I64(t) if from < t => Some(t),
                _ => return Err(invalid("empty or reversed interval")),
            };
            if periods.insert((id, from), until).is_some() {
                return Err(invalid("duplicate interval start"));
            }
            if tick < from || until.is_some_and(|t| tick >= t) {
                continue;
            }
        }
        if rows.insert(id, row).is_some() {
            return Err(invalid("multiple visible rows for key"));
        }
    }
    let mut previous: Option<(i64, Option<i64>)> = None;
    for ((id, from), until) in periods {
        if let Some((prior, end)) = previous {
            if id == prior && end.is_none_or(|t| from < t) {
                return Err(invalid("overlapping validity intervals"));
            }
        }
        previous = Some((id, until));
    }
    Ok((table.fields, rows))
}

impl History {
    /// An exact generation is required. Never silently substitute the head.
    pub fn as_of(&self, generation: u64) -> io::Result<&Snapshot> {
        self.snapshots().iter().find(|s| s.generation == generation)
            .ok_or_else(|| Error::new(ErrorKind::NotFound, "unknown generation"))
    }

    /// Return the facts valid at a tick as known in a given generation.
    pub fn valid_as_of(&self, object: u64, key: u32, v: Validity, at: Point) -> io::Result<Table> {
        let table = self.read(self.as_of(at.generation)?.id, object)?;
        let (fields, rows) = index(table, key, Some((v, at.valid_at)))?;
        Ok(Table { fields, rows: rows.into_values().collect() })
    }

    /// Compare tables with one row per non-null I64 key.
    pub fn diff(&self, object: u64, key: u32, from: u64, to: u64) -> io::Result<Diff> {
        self.compare(object, key, (from, None), (to, None))
    }

    /// Compare two independently selected knowledge/validity points.
    pub fn diff_at(&self, object: u64, key: u32, v: Validity, from: Point, to: Point)
        -> io::Result<Diff>
    {
        self.compare(object, key,
            (from.generation, Some((v, from.valid_at))),
            (to.generation, Some((v, to.valid_at))))
    }

    fn compare(&self, object: u64, key: u32, from: (u64, Option<(Validity, i64)>),
               to: (u64, Option<(Validity, i64)>)) -> io::Result<Diff> {
        let mut fields = None;
        let mut load = |(generation, filter)| -> io::Result<Rows> {
            let snapshot = self.as_of(generation)?;
            if !snapshot.objects().contains_key(&object) {
                return Ok(Rows::new());
            }
            let (schema, rows) = index(self.read(snapshot.id, object)?, key, filter)?;
            if fields.as_ref().is_some_and(|old| old != &schema) {
                return Err(invalid("incompatible schemas"));
            }
            fields = Some(schema);
            Ok(rows)
        };
        let mut a = load(from)?;
        let mut b = load(to)?;
        let fields = fields.ok_or_else(|| Error::new(ErrorKind::NotFound, "object absent at both points"))?;
        let keys: BTreeSet<_> = a.keys().chain(b.keys()).copied().collect();
        let mut changes = Vec::new();
        for key in keys {
            let before = a.remove(&key);
            let after = b.remove(&key);
            if before != after {
                changes.push(RowChange { key, before, after });
            }
        }
        Ok(Diff { fields, changes })
    }
}
