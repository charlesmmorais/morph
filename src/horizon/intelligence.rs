//! Opt-in query planning on an immutable MORPH011 reader.
use super::{bad, decode_page, Between, Field, Group, Kind, RangeSource, Reader, Table, Value, MAX_INDEX};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::ops::Range;

#[derive(Clone, Debug)]
pub enum Filter {
    Between(Between),
    And(Vec<Filter>),
    Or(Vec<Filter>),
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Maximum encoded page bytes held between scans. Zero disables caching.
    pub cache_bytes: usize,
    /// None disables coalescing. Some(0) joins adjacent misses only.
    pub max_gap: Option<usize>,
    /// Maximum number of independent requests per wave, from 1 through 8.
    pub parallelism: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { cache_bytes: 8 << 20, max_gap: Some(0), parallelism: 1 }
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Metrics {
    pub window_rows: u64,
    pub rows: u64,
    pub groups_pruned: usize,
    pub groups_examined: usize,
    pub hits: usize,
    pub misses: usize,
    pub requests: usize,
    pub waves: usize,
    pub bytes: u64,
    pub gap_bytes: u64,
    pub peak_wave_bytes: usize,
    pub cache_bytes: usize,
    pub evictions: usize,
}

impl Metrics {
    pub fn selectivity(&self) -> Option<f64> {
        (self.window_rows != 0).then(|| self.rows as f64 / self.window_rows as f64)
    }
}

// Offsets are unique inside the verified index. The cache never changes owners.
#[derive(Default)]
struct Cache {
    pages: BTreeMap<u64, (u64, Vec<u8>)>,
    age: BTreeSet<(u64, u64)>,
    tick: u64,
    bytes: usize,
}

impl Cache {
    fn get(&mut self, offset: u64) -> Option<&[u8]> {
        let (stamp, bytes) = self.pages.get_mut(&offset)?;
        self.age.remove(&(*stamp, offset));
        self.tick += 1;
        *stamp = self.tick;
        self.age.insert((*stamp, offset));
        Some(bytes)
    }

    fn insert(&mut self, offset: u64, bytes: &[u8], budget: usize, m: &mut Metrics) {
        if bytes.len() > budget { return; }
        while self.bytes + bytes.len() > budget || self.pages.len() >= 4096 {
            if let Some((_,old)) = self.age.pop_first() {
                if let Some((_,v)) = self.pages.remove(&old) {
                    self.bytes -= v.len();
                    m.evictions += 1;
                }
            } else { break; }
        }
        self.tick += 1;
        self.bytes += bytes.len();
        self.pages.insert(offset,(self.tick,bytes.to_vec()));
        self.age.insert((self.tick,offset));
    }
}

enum Expr {
    Test(usize, i64, i64),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

type Columns = BTreeMap<usize, Vec<Value>>;

impl Expr {
    fn compile(f: &Filter, fields: &[Field], depth: usize, nodes: &mut usize) -> io::Result<Self> {
        *nodes += 1;
        if depth > 16 || *nodes > 128 { return Err(bad("predicate too complex")); }
        match f {
            Filter::Between(p) => {
                let i = fields.iter().position(|c| c.id == p.field && c.kind == Kind::I64)
                    .ok_or_else(|| bad("expected I64 field"))?;
                if p.min > p.max { return Err(bad("reversed interval")); }
                Ok(Self::Test(i,p.min,p.max))
            }
            Filter::And(parts) | Filter::Or(parts) => {
                if parts.is_empty() || parts.len() > 128 { return Err(bad("invalid predicate arity")); }
                let terms = parts.iter().map(|x| Self::compile(x,fields,depth+1,nodes))
                    .collect::<io::Result<Vec<_>>>()?;
                Ok(if matches!(f, Filter::And(_)) { Self::And(terms) } else { Self::Or(terms) })
            }
        }
    }

    // Return only the columns needed by subexpressions still possible in this group.
    fn candidates(&self, g: &Group) -> Option<BTreeSet<usize>> {
        match self {
            Self::Test(i,lo,hi) => {
                let (min,max) = g.pages[*i].bounds?;
                (min <= *hi && max >= *lo).then(|| BTreeSet::from([*i]))
            }
            Self::And(terms) => {
                let mut set = BTreeSet::new();
                for t in terms { set.extend(t.candidates(g)?); }
                Some(set)
            }
            Self::Or(terms) => {
                let mut set = BTreeSet::new();
                for t in terms {
                    if let Some(fields) = t.candidates(g) { set.extend(fields); }
                }
                (!set.is_empty()).then_some(set)
            }
        }
    }

    fn matches(&self, columns: &Columns, row: usize) -> bool {
        match self {
            Self::Test(i,lo,hi) => matches!(columns.get(i).map(|v| &v[row]),
                Some(Value::I64(x)) if lo <= x && x <= hi),
            Self::And(terms) => terms.iter().all(|t| t.matches(columns,row)),
            Self::Or(terms) => terms.iter().any(|t| t.matches(columns,row)),
        }
    }
}

struct Span {
    start: u64,
    end: u64,
    fields: Vec<usize>,
}

pub struct Intelligence<S> {
    reader: Reader<S>,
    options: Options,
    cache: Cache,
}

impl<S: RangeSource> Reader<S> {
    pub fn intelligence(self, options: Options) -> io::Result<Intelligence<S>> {
        if options.cache_bytes > 64 << 20 || !(1..=8).contains(&options.parallelism)
            || options.max_gap.is_some_and(|n| n > MAX_INDEX) {
            return Err(bad("invalid intelligence options"));
        }
        Ok(Intelligence { reader:self, options, cache:Cache::default() })
    }
}

struct Planner<'a,S> {
    source: &'a mut S,
    fields: &'a [Field],
    cache: &'a mut Cache,
    options: Options,
    report: &'a mut Metrics,
}

impl<S: RangeSource> Planner<'_,S> {
    fn fetch(&mut self, g: &Group, ids: impl Iterator<Item=usize>, columns: &mut Columns) -> io::Result<()> {
        let mut spans: Vec<Span> = Vec::new();
        for i in ids {
            if columns.contains_key(&i) { continue; }
            let p = &g.pages[i];
            if let Some(bytes) = self.cache.get(p.offset) {
                columns.insert(i, decode_page(p,&self.fields[i],g.count,bytes)?);
                self.report.hits += 1;
                continue;
            }
            self.report.misses += 1;
            let end = p.offset + p.size as u64;
            if let (Some(last), Some(limit)) = (spans.last_mut(),self.options.max_gap) {
                let gap = p.offset - last.end;
                if gap <= limit as u64 && end - last.start <= MAX_INDEX as u64 {
                    last.fields.push(i);
                    last.end = end;
                    self.report.gap_bytes += gap;
                    continue;
                }
            }
            spans.push(Span { start:p.offset, end, fields:vec![i] });
        }
        for wave in spans.chunks(self.options.parallelism) {
            let mut buffers: Vec<_> = wave.iter().map(|s| (s.start,vec![0;(s.end-s.start) as usize])).collect();
            let bytes: usize = buffers.iter().map(|(_,b)| b.len()).sum();
            self.report.peak_wave_bytes = self.report.peak_wave_bytes.max(bytes);
            self.report.bytes += bytes as u64;
            self.report.requests += wave.len();
            self.report.waves += 1;
            self.source.read_many(&mut buffers)?;
            for (span,(offset,buffer)) in wave.iter().zip(buffers) {
                if offset != span.start || buffer.len() as u64 != span.end - span.start {
                    return Err(bad("range source changed buffer shape"));
                }
                for &i in &span.fields {
                    let p = &g.pages[i];
                    let a = (p.offset - offset) as usize;
                    let slice = &buffer[a..a+p.size];
                    let values = decode_page(p,&self.fields[i],g.count,slice)?;
                    self.cache.insert(p.offset,slice,self.options.cache_bytes,self.report);
                    columns.insert(i,values);
                }
            }
        }
        Ok(())
    }
}

impl<S: RangeSource> Intelligence<S> {
    pub fn reader(&self) -> &Reader<S> { &self.reader }
    pub fn clear_cache(&mut self) { self.cache = Cache::default(); }
    pub fn into_reader(self) -> Reader<S> { self.reader }

    pub fn scan(&mut self, range: Range<u64>, ids: &[u32], filter: Option<&Filter>,
                mut emit: impl FnMut(Table) -> io::Result<()>) -> io::Result<Metrics> {
        let r = &mut self.reader;
        if range.start > range.end || range.end > r.rows || ids.len() > r.fields.len() {
            return Err(bad("invalid window or projection"));
        }
        let requested: BTreeSet<_> = ids.iter().copied().collect();
        let selected: Vec<_> = (0..r.fields.len())
            .filter(|&i| ids.is_empty() || requested.contains(&r.fields[i].id)).collect();
        if !ids.is_empty() && selected.len() != ids.len() { return Err(bad("invalid field IDs")); }
        let expr = filter.map(|f| Expr::compile(f,&r.fields,1,&mut 0)).transpose()?;
        let mut m = Metrics { window_rows:range.end-range.start, cache_bytes:self.cache.bytes,
                              ..Metrics::default() };
        if range.is_empty() { return Ok(m); }
        let first = r.groups.partition_point(|g| g.start + g.count as u64 <= range.start);
        let end = r.groups.partition_point(|g| g.start < range.end);
        for g in &r.groups[first..end] {
            let mut columns = Columns::new();
            let mut mask = vec![false;g.count];
            let a = (range.start.max(g.start)-g.start) as usize;
            let b = (range.end-g.start).min(g.count as u64) as usize;
            mask[a..b].fill(true);
            m.groups_examined += 1;
            let mut planner = Planner { source:&mut r.source,fields:&r.fields,
                cache:&mut self.cache, options:self.options, report:&mut m };
            if let Some(expr) = &expr {
                let Some(fields) = expr.candidates(g) else {
                    planner.report.groups_pruned += 1;
                    continue;
                };
                planner.fetch(g,fields.into_iter(),&mut columns)?;
                for i in a..b { mask[i] = expr.matches(&columns,i); }
                if !mask.contains(&true) { continue; }
            }
            planner.fetch(g,selected.iter().copied(),&mut columns)?;
            let mut rows: Vec<Vec<Value>> = mask.iter().filter(|&&yes| yes)
                .map(|_| Vec::with_capacity(selected.len())).collect();
            for i in &selected {
                let values = columns.remove(i).ok_or_else(|| bad("missing output page"))?;
                let visible = values.into_iter().zip(&mask).filter_map(|(v,&keep)| keep.then_some(v));
                for (row,value) in rows.iter_mut().zip(visible) { row.push(value); }
            }
            m.rows += rows.len() as u64;
            emit(Table { fields:selected.iter().map(|&i| r.fields[i].clone()).collect(), rows })?;
        }
        m.cache_bytes = self.cache.bytes;
        Ok(m)
    }
}
