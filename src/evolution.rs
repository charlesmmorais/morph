//! Cost-based, copy-on-write layout selection for MORPH002.
use crate::{identity::{self, Id}, structure::{self, Table}};
use std::{collections::BTreeMap, io::{self, Cursor}};

pub type Layout = Vec<Vec<usize>>;

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason.to_owned())
}

/// A window of successful projections. Counts are aggregated by field ID set.
#[derive(Default, Debug)]
pub struct Trace(BTreeMap<Vec<u32>, u32>);

impl Trace {
    pub fn record(&mut self, ids: &[u32], count: u32) -> io::Result<()> {
        if ids.len() > 256 || count == 0 || ids.contains(&0) {
            return Err(invalid("invalid projection or frequency"));
        }
        let mut key = ids.to_vec();
        key.sort_unstable();
        key.dedup();
        if key.len() != ids.len() { return Err(invalid("duplicate field")); }
        if self.0.len() == 1024 && !self.0.contains_key(&key) {
            return Err(invalid("trace full"));
        }
        let n = self.0.entry(key).or_default();
        *n = n.checked_add(count).ok_or_else(|| invalid("frequency overflow"))?;
        Ok(())
    }

    /// Count only projections successfully decoded from the supplied table.
    pub fn project(&mut self, bytes: &[u8], ids: &[u32]) -> io::Result<Table> {
        let table = structure::project(Cursor::new(bytes), ids)?;
        self.record(ids, 1)?;
        Ok(table)
    }
}

/// Integer cost weights in the same unit. Storage is charged once per horizon.
#[derive(Clone, Copy, Debug)]
pub struct Policy {
    pub windows: u16,
    pub storage_byte: u32,
    pub read_byte: u32,
    pub group_access: u32,
    pub decode_cell: u32,
    pub rewrite_byte: u32,
    pub peak_byte: u32,
    pub margin_bps: u32,
    pub cooldown: u64,
}

impl Default for Policy {
    fn default() -> Self {
        Self { windows: 4, storage_byte: 1, read_byte: 1, group_access: 256,
               decode_cell: 1, rewrite_byte: 2, peak_byte: 0, margin_bps: 500, cooldown: 2 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy { Current, Row, Column, CoAccess }

#[derive(Debug)]
pub struct Estimate {
    pub strategy: Strategy,
    pub layout: Layout,
    pub file_bytes: usize,
    /// Per observed window, including the directory on every projection.
    pub read_bytes: u128,
    pub accesses: u128,
    pub decoded_cells: u128,
    pub peak_group: usize,
    pub rewrite: u128,
    pub total: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { NoGain, Margin, Cooldown, Rewrite }

#[derive(Debug)]
pub struct Outcome {
    pub estimates: Vec<Estimate>,
    pub decision: Decision,
    pub selected: usize,
    pub logical_id: Id,
    pub source_id: Id,
    pub output_id: Id,
    /// None means keep the exact input. The input is never modified.
    pub replacement: Option<Vec<u8>>,
}

struct Profile {
    sizes: Vec<usize>,
    signatures: Vec<Vec<usize>>,
    frequencies: Vec<u32>,
    rows: usize,
    original: usize,
    fixed: usize,
}

impl Profile {
    fn build(t: &Table, trace: &Trace, original: usize, groups: usize) -> io::Result<Self> {
        let mut signatures = vec![Vec::new(); t.fields.len()];
        let mut frequencies = Vec::new();
        for (q, (ids, count)) in trace.0.iter().enumerate() {
            let mut found = 0;
            for (i, f) in t.fields.iter().enumerate() {
                if ids.is_empty() || ids.binary_search(&f.id).is_ok() {
                    signatures[i].push(q);
                    found += 1;
                }
            }
            if !ids.is_empty() && found != ids.len() { return Err(invalid("unknown field")); }
            frequencies.push(*count);
        }
        let mut sizes = vec![0; t.fields.len()];
        let mut buf = Vec::new();
        for row in &t.rows {
            for (i, value) in row.iter().enumerate() {
                buf.clear();
                structure::encode(&mut buf, &t.fields[i], value)?;
                sizes[i] += buf.len();
            }
        }
        // Only the pair (field count, payload length) varies per group.
        Ok(Self { sizes, signatures, frequencies, rows: t.rows.len(), original,
                  fixed: original - 8 * groups })
    }

    fn co_access(&self) -> Layout {
        let mut classes = BTreeMap::new();
        let mut layout: Layout = Vec::new();
        for (i, signature) in self.signatures.iter().enumerate() {
            let index = *classes.entry(signature).or_insert_with(|| {
                layout.push(Vec::new());
                layout.len() - 1
            });
            layout[index].push(i);
        }
        layout
    }

    fn score(&self, strategy: Strategy, layout: Layout, policy: Policy, current: &Layout) -> Estimate {
        let file_bytes = self.fixed + 8 * layout.len();
        let header = file_bytes - self.sizes.iter().sum::<usize>();
        let mut read_bytes = header as u128 * self.frequencies.iter().map(|&x| x as u128).sum::<u128>();
        let (mut accesses, mut decoded_cells, mut peak_group) = (0, 0, 0);
        let mut touched = vec![false; self.frequencies.len()];
        for group in &layout {
            touched.fill(false);
            let mut bytes = 0;
            for &i in group {
                bytes += self.sizes[i];
                for &q in &self.signatures[i] { touched[q] = true; }
            }
            let count: u128 = self.frequencies.iter().zip(&touched)
                .filter_map(|(&n, &hit)| hit.then_some(n as u128)).sum();
            if count > 0 { peak_group = peak_group.max(bytes); }
            accesses += count;
            read_bytes += count * bytes as u128;
            decoded_cells += count * (group.len() * self.rows) as u128;
        }
        // u128 covers 1024 queries × u32 frequency × u16 windows × u32 weights
        // with at most 17 MiB per projection under the Structure limits.
        let rewrite = if layout == *current { 0 } else {
            (self.original + file_bytes) as u128 * policy.rewrite_byte as u128
        };
        let total = file_bytes as u128 * policy.storage_byte as u128
            + peak_group as u128 * policy.peak_byte as u128 + rewrite
            + policy.windows as u128 * (read_bytes * policy.read_byte as u128
                + accesses * policy.group_access as u128 + decoded_cells * policy.decode_cell as u128);
        Estimate { strategy, layout, file_bytes, read_bytes, accesses, decoded_cells,
                   peak_group, rewrite, total }
    }
}

/// Verify a trusted MLID, evaluate four layouts and materialize only a justified change.
/// Epochs count completed windows. Persist last_change only after adopting the replacement.
pub fn evolve(bytes: &[u8], expected: Id, trace: &Trace, p: Policy,
              epoch: u64, last_change: Option<u64>) -> io::Result<Outcome> {
    if trace.0.is_empty() || p.windows == 0 || p.margin_bps > 10_000
        || last_change.is_some_and(|last| last > epoch) {
        return Err(invalid("invalid trace, policy or epoch"));
    }
    let (table, current) = structure::project_with_layout(Cursor::new(bytes), &[])?;
    if identity::logical_id(&table)? != expected { return Err(invalid("source MLID mismatch")); }
    let profile = Profile::build(&table, trace, bytes.len(), current.len())?;
    let n = table.fields.len();
    let estimates: Vec<_> = [
        (Strategy::Current, current.clone()),
        (Strategy::Row, vec![(0..n).collect()]),
        (Strategy::Column, (0..n).map(|i| vec![i]).collect()),
        (Strategy::CoAccess, profile.co_access()),
    ].into_iter().map(|(s,l)| profile.score(s,l,p,&current)).collect();
    let best = (0..estimates.len()).min_by_key(|&i| estimates[i].total).unwrap();
    let base = estimates[0].total;
    let margin = base / 10_000 * p.margin_bps as u128
        + (base % 10_000) * p.margin_bps as u128 / 10_000;
    let decision = if best == 0 { Decision::NoGain }
        else if base - estimates[best].total <= margin { Decision::Margin }
        else if last_change.is_some_and(|last| epoch - last < p.cooldown) { Decision::Cooldown }
        else { Decision::Rewrite };
    let source_id = identity::physical_id(bytes)?;
    let mut result = Outcome { estimates, decision, selected: 0, logical_id: expected,
        source_id, output_id: source_id, replacement: None };
    if decision == Decision::Rewrite {
        let mut out = Vec::new();
        let target = &result.estimates[best];
        structure::write(&mut out, &table, &target.layout)?;
        let check = structure::project(Cursor::new(&out), &[])?;
        if out.len() != target.file_bytes || table != check || identity::logical_id(&check)? != expected {
            return Err(io::Error::other("layout verification failed"));
        }
        result.selected = best;
        result.output_id = identity::physical_id(out.as_slice())?;
        result.replacement = Some(out);
    }
    Ok(result)
}
