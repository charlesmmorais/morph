//! Dimensions. Native directed property multigraphs (profile 2, version 1).
use crate::identity::{self, Id, LogicalProfile};
use std::{collections::BTreeSet, io};

pub mod query;
pub mod storage;
mod analytics;
pub use analytics::{Network, Rank, WeightedPath, Partition, Patterns};
mod intelligence;
pub use intelligence::{Analytics, Communities, Degree, Path, Workload};
mod history;
pub use history::{GraphStore, Update, read_at};

const LIMIT: usize = 64 << 20;
const MAGIC: &[u8; 8] = b"MORPH012";

fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid MORPH graph")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value { Null, Bool(bool), Integer(i64), Text(String), Reference(u64) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attributes {
    pub label: String,
    pub properties: Vec<(String, Value)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vertex { pub id: u64, pub attrs: Attributes }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge { pub id: u64, pub src: u64, pub dst: u64, pub attrs: Attributes }

/// Immutable, validated, sorted records. Duplicate inputs are never overwritten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    vertices: Vec<Vertex>,
    edges: Vec<Edge>,
}

fn text(out: &mut Vec<u8>, s: &str) -> io::Result<()> {
    if s.len() > 65535 || out.len() + 4 + s.len() > LIMIT { return Err(bad()); }
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s.as_bytes());
    Ok(())
}

impl Attributes {
    fn encode(&self, out: &mut Vec<u8>) -> io::Result<()> {
        if self.label.is_empty() || self.properties.len() > 1024 { return Err(bad()); }
        text(out, &self.label)?;
        out.extend((self.properties.len() as u32).to_le_bytes());
        let mut prev = "";
        for (k, v) in &self.properties {
            if k.as_str() <= prev { return Err(bad()); }
            prev = k;
            text(out, k)?;
            match v {
                Value::Null => out.push(0),
                Value::Bool(b) => out.extend([1, *b as u8]),
                Value::Integer(n) => { out.push(2); out.extend(n.to_le_bytes()); }
                Value::Text(s) => { out.push(3); text(out, s)?; }
                Value::Reference(0) => return Err(bad()),
                Value::Reference(n) => { out.push(4); out.extend(n.to_le_bytes()); }
            }
        }
        if out.len() > LIMIT { return Err(bad()); }
        Ok(())
    }
}

impl Graph {
    pub fn new(vertices: Vec<Vertex>, edges: Vec<Edge>) -> io::Result<Self> {
        if vertices.len() > 1_000_000 || edges.len() > 4_000_000 { return Err(bad()); }
        let graph = Self::sorted(vertices,edges)?;
        graph.canonical_bytes()?;
        Ok(graph)
    }

    /// Validate one record at a time. Large graphs may exceed the file profile.
    pub fn in_memory(vertices: Vec<Vertex>, edges: Vec<Edge>) -> io::Result<Self> {
        if vertices.len()>1_000_000 || edges.len()>10_000_000 {return Err(bad());}
        let graph=Self::sorted(vertices,edges)?;
        let mut scratch=Vec::new();
        graph.write_records(&mut scratch,true)?;
        Ok(graph)
    }

    fn sorted(mut vertices:Vec<Vertex>,mut edges:Vec<Edge>) -> io::Result<Self> {
        vertices.sort_unstable_by_key(|v| v.id);
        edges.sort_unstable_by_key(|e| e.id);
        for a in vertices.iter_mut().map(|v| &mut v.attrs)
            .chain(edges.iter_mut().map(|e| &mut e.attrs)) {
            if a.properties.len() > 1024 { return Err(bad()); }
            a.properties.sort_unstable_by(|a,b| a.0.cmp(&b.0));
        }
        Ok(Self {vertices,edges})
    }

    pub fn vertices(&self) -> &[Vertex] { &self.vertices }
    pub fn edges(&self) -> &[Edge] { &self.edges }

    fn position(&self, id: u64) -> io::Result<usize> {
        self.vertices.binary_search_by_key(&id, |v| v.id).map_err(|_| bad())
    }

    pub fn references(&self) -> impl Iterator<Item=u64> + '_ {
        self.vertices.iter().map(|v| &v.attrs).chain(self.edges.iter().map(|e| &e.attrs))
            .flat_map(|a| &a.properties).filter_map(|(_,v)| match v {
                Value::Reference(id) => Some(*id), _ => None,
            })
    }

    pub fn validate_references(&self, objects: &BTreeSet<u64>) -> io::Result<()> {
        if self.references().all(|id| objects.contains(&id)) { Ok(()) } else { Err(bad()) }
    }

    pub fn from_canonical(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > LIMIT { return Err(bad()); }
        let mut r = Input(bytes);
        let (n,m) = (r.num()?,r.num()?);
        if n > 1_000_000 || m > 4_000_000 || 17*n + 33*m > r.0.len() { return Err(bad()); }
        let mut vertices = Vec::new();
        let mut edges = Vec::new();
        for _ in 0..n { vertices.push(Vertex { id:r.id()?, attrs:r.attrs()? }); }
        for _ in 0..m {
            edges.push(Edge { id:r.id()?, src:r.id()?, dst:r.id()?, attrs:r.attrs()? });
        }
        let g = Self { vertices, edges };
        if !r.0.is_empty() || g.canonical_bytes()? != bytes { return Err(bad()); }
        Ok(g)
    }
}

impl LogicalProfile for Graph {
    const PROFILE_ID: u32 = 2;
    const CANONICAL_VERSION: u32 = 1;

    fn canonical_bytes(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        out.extend((self.vertices.len() as u32).to_le_bytes());
        out.extend((self.edges.len() as u32).to_le_bytes());
        self.write_records(&mut out,false)?;
        Ok(out)
    }
}

impl Graph {
    fn write_records(&self, out:&mut Vec<u8>,scratch:bool) -> io::Result<()> {
        let mut prev = 0;
        for v in &self.vertices {
            if v.id <= prev { return Err(bad()); }
            if scratch {out.clear();}
            prev = v.id;
            out.extend(v.id.to_le_bytes());
            v.attrs.encode(out)?;
        }
        prev = 0;
        for e in &self.edges {
            if e.id <= prev { return Err(bad()); }
            if scratch {out.clear();}
            prev = e.id;
            self.position(e.src)?;
            self.position(e.dst)?;
            for id in [e.id,e.src,e.dst] { out.extend(id.to_le_bytes()); }
            e.attrs.encode(out)?;
        }
        Ok(())
    }
}

struct Input<'a>(&'a [u8]);
impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let (a,b) = self.0.split_at_checked(n).ok_or_else(bad)?;
        self.0 = b;
        Ok(a)
    }
    fn fixed<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| bad())
    }
    fn num(&mut self) -> io::Result<usize> { Ok(u32::from_le_bytes(self.fixed()?) as usize) }
    fn id(&mut self) -> io::Result<u64> { Ok(u64::from_le_bytes(self.fixed()?)) }
    fn string(&mut self) -> io::Result<String> {
        let n = self.num()?;
        if n > 65535 { return Err(bad()); }
        Ok(std::str::from_utf8(self.take(n)?).map_err(|_| bad())?.to_owned())
    }
    fn attrs(&mut self) -> io::Result<Attributes> {
        let label = self.string()?;
        let n = self.num()?;
        if n > 1024 || n*6 > self.0.len() { return Err(bad()); }
        let mut properties = Vec::new();
        for _ in 0..n {
            let key = self.string()?;
            let value = match self.fixed::<1>()?[0] {
                0 => Value::Null,
                1 => Value::Bool(match self.fixed::<1>()?[0] {
                    0 => false, 1 => true, _ => return Err(bad()),
                }),
                2 => Value::Integer(i64::from_le_bytes(self.fixed()?)),
                3 => Value::Text(self.string()?),
                4 => Value::Reference(self.id()?),
                _ => return Err(bad()),
            };
            properties.push((key,value));
        }
        Ok(Attributes { label, properties })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Layout { EdgeList = 0, Csr = 1, Csc = 2 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction { Out, In }

/// One slot is a zero-based position in the canonical edge catalog.
pub struct Reader {
    graph: Graph,
    layout: Layout,
    offsets: Vec<u32>,
    slots: Vec<u32>,
}

impl Reader {
    pub fn build(graph: Graph, layout: Layout) -> Self {
        let mut offsets = Vec::new();
        let mut slots = Vec::new();
        if layout != Layout::EdgeList {
            let owner = |e: &Edge| if layout == Layout::Csr { e.src } else { e.dst };
            slots.extend(0..graph.edges.len() as u32);
            slots.sort_unstable_by_key(|&i| (owner(&graph.edges[i as usize]),i));
            let mut pos = 0;
            for v in &graph.vertices {
                offsets.push(pos as u32);
                while pos < slots.len() && owner(&graph.edges[slots[pos] as usize]) == v.id {
                    pos += 1;
                }
            }
            offsets.push(pos as u32);
        }
        Self { graph, layout, offsets, slots }
    }

    pub fn graph(&self) -> &Graph { &self.graph }
    pub fn layout(&self) -> Layout { self.layout }
    pub fn offsets(&self) -> &[u32] { &self.offsets }
    pub fn slots(&self) -> &[u32] { &self.slots }

    pub fn incident(&self, vertex: u64, direction: Direction)
        -> io::Result<Box<dyn Iterator<Item=&Edge> + '_>> {
        let i = self.graph.position(vertex)?;
        if matches!((self.layout,direction),(Layout::Csr,Direction::Out)|(Layout::Csc,Direction::In)) {
            let range = self.offsets[i] as usize..self.offsets[i+1] as usize;
            Ok(Box::new(self.slots[range].iter().map(|&j| &self.graph.edges[j as usize])))
        } else {
            Ok(Box::new(self.graph.edges.iter().filter(move |e| match direction {
                Direction::Out => e.src == vertex, Direction::In => e.dst == vertex,
            })))
        }
    }

    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let c = self.graph.canonical_bytes()?;
        let mut bytes = MAGIC.to_vec();
        bytes.push(self.layout as u8);
        bytes.extend((c.len() as u32).to_le_bytes());
        bytes.extend(c);
        for i in self.offsets.iter().chain(&self.slots) { bytes.extend(i.to_le_bytes()); }
        bytes.extend(identity::logical_id(&self.graph)?);
        Ok(bytes)
    }

    pub fn open(bytes: &[u8], expected: Id) -> io::Result<Self> {
        let mut r = Input(bytes);
        if r.take(8)? != MAGIC { return Err(bad()); }
        let layout = match r.fixed::<1>()?[0] {
            0 => Layout::EdgeList, 1 => Layout::Csr, 2 => Layout::Csc, _ => return Err(bad()),
        };
        let len = r.num()?;
        let graph = Graph::from_canonical(r.take(len)?)?;
        let mut offsets = Vec::new();
        let mut slots = Vec::new();
        if layout != Layout::EdgeList {
            let (n,m) = (graph.vertices.len(),graph.edges.len());
            if r.0.len() != 4*(n+1+m)+32 { return Err(bad()); }
            for _ in 0..=n { offsets.push(u32::from_le_bytes(r.fixed()?)); }
            if offsets[0] != 0 || offsets[n] as usize != m || offsets.windows(2).any(|w| w[0]>w[1]) {
                return Err(bad());
            }
            for (v,w) in graph.vertices.iter().zip(offsets.windows(2)) {
                let mut previous = None;
                for _ in w[0]..w[1] {
                    let slot = u32::from_le_bytes(r.fixed()?);
                    let e = graph.edges.get(slot as usize).ok_or_else(bad)?;
                    let owner = if layout == Layout::Csr { e.src } else { e.dst };
                    // Unique owner + strictly increasing positions + m slots imply a permutation.
                    if owner != v.id || previous.is_some_and(|p| p >= slot) { return Err(bad()); }
                    previous = Some(slot);
                    slots.push(slot);
                }
            }
        }
        if r.fixed::<32>()? != expected || !r.0.is_empty() || identity::logical_id(&graph)? != expected {
            return Err(bad());
        }
        Ok(Self { graph, layout, offsets, slots })
    }
}
