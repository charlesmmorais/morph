//! MORPH011. Stream bounded row groups and query verified column pages.
mod source;
mod intelligence;
pub use intelligence::{Filter, Intelligence, Metrics, Options};
pub use source::{HttpSource, RangeSource};
use crate::identity::{self, Id};
use crate::structure::{self, Field, Kind, Table, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::io::{self, Cursor, Write};
use std::ops::Range;

const MAGIC: &[u8;8] = b"MORPH011";
const FOOTER: u64 = 44;
const MAX_INDEX: usize = 8 << 20;
const MAX_PAGE: usize = 4 << 20;
const MAX_GROUP: usize = 16 << 20;
const MAX_PAGES: usize = 65_536;
const MAX_ROWS: usize = 8192;

fn bad(reason: &'static str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData,reason) }
fn root(index: &[u8]) -> Id {
    Sha256::new().chain_update(b"MORPH:HORIZON:v1\0").chain_update(index).finalize().into()
}

fn stats<'a>(values: impl Iterator<Item=&'a Value>) -> Option<(i64,i64)> {
    let mut bounds = None;
    for value in values {
        if let Value::I64(x) = *value {
            let (lo,hi) = bounds.unwrap_or((x,x));
            bounds = Some((lo.min(x),hi.max(x)));
        }
    }
    bounds
}

#[derive(Clone, Copy, Debug)]
pub struct Seal {
    pub index_id: Id,
    pub bytes: u64,
    pub rows: u64,
}

/// Write to a new empty stream. Discard partial output on error.
/// Each input item supplies one nonempty row group.
pub fn write(out: &mut impl Write, fields: &[Field],
             batches: impl IntoIterator<Item=io::Result<Table>>) -> io::Result<Seal> {
    let mut schema = Vec::new();
    structure::write(&mut schema,&Table { fields: fields.to_vec(), rows: vec![] },
                     &[(0..fields.len()).collect()])?;
    let mut index = (schema.len() as u32).to_le_bytes().to_vec();
    index.extend(schema);
    let count_at = index.len();
    index.extend(0u32.to_le_bytes());
    let mut count = 0u32;
    let mut rows = 0u64;
    let mut offset = MAGIC.len() as u64;
    out.write_all(MAGIC)?;
    for batch in batches {
        let t = batch?;
        count += 1;
        if t.fields != fields || !(1..=MAX_ROWS).contains(&t.rows.len())
            || count as usize * fields.len() > MAX_PAGES
            || t.rows.len()*fields.len() > 1_000_000
            || t.rows.iter().any(|r| r.len() != fields.len()) {
            return Err(bad("invalid batch schema, width or size"));
        }
        index.extend((t.rows.len() as u32).to_le_bytes());
        rows += t.rows.len() as u64;
        let mut size = 0;
        for (i,field) in fields.iter().enumerate() {
            let mut page = Vec::new();
            for row in &t.rows {
                let len = match &row[i] {
                    Value::Utf8(s) => s.len(),
                    Value::Bytes(b) => b.len(),
                    _ => 0,
                };
                if len > MAX_PAGE - page.len() { return Err(bad("cell too large")); }
                structure::encode(&mut page,field,&row[i])?;
                if page.len() > MAX_PAGE { return Err(bad("page too large")); }
            }
            size += page.len();
            if size > MAX_GROUP { return Err(bad("group too large")); }
            let bounds = stats(t.rows.iter().map(|r| &r[i]));
            let (lo,hi) = bounds.unwrap_or((0,0));
            index.extend(offset.to_le_bytes());
            index.extend((page.len() as u32).to_le_bytes());
            index.push(bounds.is_some() as u8);
            index.extend(lo.to_le_bytes());
            index.extend(hi.to_le_bytes());
            index.extend(identity::physical_id(&page[..])?);
            out.write_all(&page)?;
            offset += page.len() as u64;
        }
    }
    if index.len() > MAX_INDEX { return Err(bad("index too large")); }
    index[count_at..count_at+4].copy_from_slice(&count.to_le_bytes());
    let index_id = root(&index);
    out.write_all(&index)?;
    out.write_all(&(index.len() as u32).to_le_bytes())?;
    out.write_all(&index_id)?;
    out.write_all(MAGIC)?;
    out.flush()?;
    Ok(Seal { index_id, bytes: offset + index.len() as u64 + FOOTER, rows })
}

struct Page {
    offset: u64,
    size: usize,
    bounds: Option<(i64,i64)>,
    digest: Id,
}

struct Group {
    start: u64,
    count: usize,
    pages: Vec<Page>,
}

fn take<const N:usize>(input: &mut &[u8]) -> io::Result<[u8;N]> {
    let (prefix,tail) = input.split_at_checked(N).ok_or_else(|| bad("short index"))?;
    *input = tail;
    prefix.try_into().map_err(|_| bad("short index"))
}

fn number(input: &mut &[u8]) -> io::Result<usize> {
    Ok(u32::from_le_bytes(take(input)?) as usize)
}

#[derive(Clone, Copy, Debug)]
pub struct Between {
    pub field: u32,
    pub min: i64,
    pub max: i64,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Scan {
    pub groups_skipped: usize,
    pub pages: usize,
    pub bytes: u64,
    pub rows: u64,
}

pub struct Reader<S> {
    source: S,
    fields: Vec<Field>,
    groups: Vec<Group>,
    rows: u64,
    metadata_bytes: u64,
}

impl<S: RangeSource> Reader<S> {
    /// Supply the writer's trusted index ID independently from the data source.
    pub fn open(mut source: S, expected: Id) -> io::Result<Self> {
        let size = source.size()?;
        if size < 8 + FOOTER { return Err(bad("short file")); }
        let mut header = [0;8];
        source.read_at(0,&mut header)?;
        let mut footer = [0;FOOTER as usize];
        source.read_at(size-FOOTER,&mut footer)?;
        let mut tail = &footer[..];
        let len = number(&mut tail)?;
        if &header != MAGIC || take::<32>(&mut tail)? != expected || tail != MAGIC
            || len > MAX_INDEX || len as u64 > size - FOOTER - 8 {
            return Err(bad("invalid envelope or unexpected index ID"));
        }
        let index_at = size - FOOTER - len as u64;
        let mut data = vec![0;len];
        source.read_at(index_at,&mut data)?;
        if root(&data) != expected { return Err(bad("index digest mismatch")); }
        let mut input = &data[..];
        let schema_len = number(&mut input)?;
        let (schema,rest) = input.split_at_checked(schema_len).ok_or_else(|| bad("short schema"))?;
        if schema.get(8..12) != Some(&[0u8;4][..]) { return Err(bad("expected empty schema")); }
        let fields = structure::project(Cursor::new(schema),&[])?.fields;
        input = rest;
        let count = number(&mut input)?;
        if count > MAX_PAGES / fields.len() || input.len() != count * (4 + 61 * fields.len()) {
            return Err(bad("invalid index length"));
        }
        let mut groups = Vec::new();
        let mut rows = 0;
        let mut next = 8u64;
        for _ in 0..count {
            let n = number(&mut input)?;
            if !(1..=MAX_ROWS).contains(&n) || n*fields.len() > 1_000_000 {
                return Err(bad("invalid row group"));
            }
            let mut pages = Vec::new();
            let mut total = 0;
            for field in &fields {
                let offset = u64::from_le_bytes(take(&mut input)?);
                let size = number(&mut input)?;
                let flag = take::<1>(&mut input)?[0];
                let lo = i64::from_le_bytes(take(&mut input)?);
                let hi = i64::from_le_bytes(take(&mut input)?);
                let bounds = match flag {
                    0 if lo == 0 && hi == 0 && (field.kind != Kind::I64 || field.nullable) => None,
                    1 if field.kind == Kind::I64 && lo <= hi => Some((lo,hi)),
                    _ => return Err(bad("invalid page statistics")),
                };
                if offset != next || !(n..=MAX_PAGE).contains(&size) {
                    return Err(bad("invalid page range"));
                }
                total += size;
                if total > MAX_GROUP { return Err(bad("group too large")); }
                next += size as u64;
                pages.push(Page { offset,size,bounds,digest:take(&mut input)? });
            }
            groups.push(Group { start:rows, count:n, pages });
            rows += n as u64;
        }
        if next != index_at { return Err(bad("payload length mismatch")); }
        Ok(Self { source, fields, groups, rows, metadata_bytes:52 + len as u64 })
    }

    pub fn fields(&self) -> &[Field] { &self.fields }
    pub fn rows(&self) -> u64 { self.rows }
    pub fn metadata_bytes(&self) -> u64 { self.metadata_bytes }
    pub fn into_source(self) -> S { self.source }

    /// Rows are zero-based and half-open. Empty projection selects all fields.
    /// Each emitted batch is verified, but a later read can still fail.
    pub fn scan(&mut self, range: Range<u64>, ids: &[u32], predicate: Option<Between>,
                mut emit: impl FnMut(Table) -> io::Result<()>) -> io::Result<Scan> {
        if range.start > range.end || range.end > self.rows || ids.len() > self.fields.len() {
            return Err(bad("invalid range or projection"));
        }
        let requested: BTreeSet<_> = ids.iter().copied().collect();
        let selected: Vec<_> = (0..self.fields.len())
            .filter(|&i| ids.is_empty() || requested.contains(&self.fields[i].id)).collect();
        if !ids.is_empty() && ids.len() != selected.len() { return Err(bad("invalid field IDs")); }
        let filter = if let Some(p) = predicate {
            let i = self.fields.iter().position(|f| f.id == p.field && f.kind == Kind::I64)
                .ok_or_else(|| bad("filter requires I64"))?;
            if p.min > p.max { return Err(bad("reversed bounds")); }
            Some((i,p))
        } else { None };
        let mut report = Scan::default();
        if range.is_empty() {
            report.groups_skipped = self.groups.len();
            return Ok(report);
        }
        let first = self.groups.partition_point(|g| g.start + g.count as u64 <= range.start);
        let end = self.groups.partition_point(|g| g.start < range.end);
        report.groups_skipped = first + self.groups.len() - end;
        for g in &self.groups[first..end] {
            let from = range.start.max(g.start);
            let to = range.end.min(g.start + g.count as u64);
            let mut mask = vec![false;g.count];
            mask[(from-g.start) as usize..(to-g.start) as usize].fill(true);
            let mut cached = None;
            if let Some((i,p)) = filter {
                if !g.pages[i].bounds.is_some_and(|(lo,hi)| lo <= p.max && hi >= p.min) {
                    report.groups_skipped += 1;
                    continue;
                }
                let values = load(&mut self.source,g,i,&self.fields[i],&mut report)?;
                for (keep,v) in mask.iter_mut().zip(&values) {
                    *keep &= matches!(v,Value::I64(x) if p.min <= *x && *x <= p.max);
                }
                if !mask.contains(&true) { continue; }
                cached = Some(values);
            }
            let mut rows: Vec<Vec<Value>> = mask.iter().filter(|&&yes| yes)
                .map(|_| Vec::with_capacity(selected.len())).collect();
            for &i in &selected {
                let values = if filter.is_some_and(|(column,_)| column == i) {
                    cached.take().ok_or_else(|| bad("missing predicate page"))?
                } else {
                    load(&mut self.source,g,i,&self.fields[i],&mut report)?
                };
                for (row,(v,_)) in rows.iter_mut().zip(values.into_iter().zip(&mask).filter(|(_,yes)| **yes)) {
                    row.push(v);
                }
            }
            report.rows += rows.len() as u64;
            let fields = selected.iter().map(|&i| self.fields[i].clone()).collect();
            emit(Table { fields, rows })?;
        }
        Ok(report)
    }
}

fn load(source: &mut impl RangeSource, g: &Group, i: usize, field: &Field,
        report: &mut Scan) -> io::Result<Vec<Value>> {
    let page = &g.pages[i];
    let mut bytes = vec![0;page.size];
    source.read_at(page.offset,&mut bytes)?;
    let values = decode_page(page,field,g.count,&bytes)?;
    report.pages += 1;
    report.bytes += page.size as u64;
    Ok(values)
}

fn decode_page(page: &Page, field: &Field, count: usize, bytes: &[u8]) -> io::Result<Vec<Value>> {
    if identity::physical_id(bytes)? != page.digest { return Err(bad("page digest mismatch")); }
    let mut input = bytes;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let limit = input.len();
        values.push(structure::decode_bounded(&mut input,field,limit)?);
    }
    if !input.is_empty() || stats(values.iter()) != page.bounds {
        return Err(bad("page data disagrees with index"));
    }
    Ok(values)
}
