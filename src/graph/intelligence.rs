//! Iterative algorithms over a verified, immutable graph. No changes to MORPH012.
use super::{bad, Direction, Edge, Graph, Layout, Reader};
use std::{collections::{BTreeMap, VecDeque}, io};

#[derive(Debug, PartialEq, Eq)]
pub struct Path {
    pub vertices: Vec<u64>,
    pub edges: Vec<u64>,
}

#[derive(Debug, PartialEq)]
pub struct Degree {
    pub vertex: u64,
    pub incoming: usize,
    pub outgoing: usize,
    /// Fraction of other vertices connected in either direction, ignoring multiplicity.
    pub centrality: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Communities {
    pub groups: Vec<Vec<u64>>,
    pub passes: usize,
    pub converged: bool,
}

/// Counts neighborhood accesses, including those inside algorithms.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Workload {
    pub outgoing: u64,
    pub incoming: u64,
}

impl Workload {
    /// Save one direction only. Keep ties and changes at or below the switch margin.
    pub fn recommend(self, current: Layout, margin: u64) -> Layout {
        if self.outgoing.saturating_sub(self.incoming) > margin { Layout::Csr }
        else if self.incoming.saturating_sub(self.outgoing) > margin { Layout::Csc }
        else { current }
    }
}

#[derive(Default)]
struct Index { offsets: Vec<u32>, slots: Vec<u32> }

impl Index {
    fn build(g: &Graph, d: Direction) -> Self {
        let rank = |e: &Edge| g.position(if d == Direction::Out { e.src } else { e.dst })
            .expect("validated endpoint");
        let mut offsets = vec![0u32; g.vertices.len()+1];
        for e in &g.edges { offsets[rank(e)+1] += 1; }
        for i in 1..offsets.len() { offsets[i] += offsets[i-1]; }
        let mut next = offsets.clone();
        let mut slots = vec![0;g.edges.len()];
        for (i,e) in g.edges.iter().enumerate() {
            let p = &mut next[rank(e)];
            slots[*p as usize] = i as u32;
            *p += 1;
        }
        Self { offsets, slots }
    }
}

/// Accesses build only the missing direction. Existing offsets and slots are moved, not copied.
pub struct Analytics {
    graph: Graph,
    original: Layout,
    out: Option<Index>,
    incoming: Option<Index>,
    workload: Workload,
}

impl Reader {
    pub fn analytics(self) -> Analytics {
        let index = Index { offsets:self.offsets, slots:self.slots };
        let (out,incoming) = match self.layout {
            Layout::Csr => (Some(index),None),
            Layout::Csc => (None,Some(index)),
            Layout::EdgeList => (None,None),
        };
        Analytics { graph:self.graph, original:self.layout, out, incoming, workload:Workload::default() }
    }
}

impl Analytics {
    pub fn graph(&self) -> &Graph { &self.graph }
    pub fn workload(&self) -> Workload { self.workload }
    pub fn reset_workload(&mut self) { self.workload = Workload::default(); }

    pub fn index_bytes(&self) -> usize {
        self.out.iter().chain(&self.incoming)
            .map(|x| 4*(x.offsets.len()+x.slots.len())).sum()
    }

    pub fn prepare(&mut self, d: Direction) {
        let index = if d == Direction::Out { &mut self.out } else { &mut self.incoming };
        if index.is_none() { *index = Some(Index::build(&self.graph,d)); }
    }

    /// End the observation window and return a standard reader. No file writes.
    pub fn into_adapted(mut self, margin: u64) -> Reader {
        let layout = self.workload.recommend(self.original,margin);
        let index = match layout {
            Layout::EdgeList => Index::default(),
            Layout::Csr => { self.prepare(Direction::Out); self.out.unwrap() }
            Layout::Csc => { self.prepare(Direction::In); self.incoming.unwrap() }
        };
        Reader { graph:self.graph, layout, offsets:index.offsets, slots:index.slots }
    }

    fn neighborhood(&mut self, i: usize, d: Direction) -> (&Graph,&[u32]) {
        self.prepare(d);
        let (index,count) = match d {
            Direction::Out => (self.out.as_ref().unwrap(),&mut self.workload.outgoing),
            Direction::In => (self.incoming.as_ref().unwrap(),&mut self.workload.incoming),
        };
        *count = count.saturating_add(1);
        (&self.graph,&index.slots[index.offsets[i] as usize..index.offsets[i+1] as usize])
    }

    fn neighbors(&mut self, i: usize, d: Direction, buf: &mut Vec<(usize,u64)>) {
        let (g,slots) = self.neighborhood(i,d);
        buf.clear();
        for &slot in slots {
            let e = &g.edges[slot as usize];
            let id = if d == Direction::Out { e.dst } else { e.src };
            buf.push((g.position(id).expect("validated endpoint"),e.id));
        }
    }

    pub fn incident(&mut self, id: u64, d: Direction) -> io::Result<Vec<&Edge>> {
        let i = self.graph.position(id)?;
        let (g,slots) = self.neighborhood(i,d);
        Ok(slots.iter().map(|&s| &g.edges[s as usize]).collect())
    }

    fn search(&mut self, start: usize, d: Direction, target: Option<usize>)
        -> (Vec<u64>,Vec<Option<(usize,u64)>>) {
        let mut parent = vec![None;self.graph.vertices.len()];
        parent[start] = Some((start,0));
        let mut queue = VecDeque::from([start]);
        let mut order = Vec::new();
        let mut buf = Vec::new();
        while let Some(i) = queue.pop_front() {
            order.push(self.graph.vertices[i].id);
            if target == Some(i) { break; }
            self.neighbors(i,d,&mut buf);
            for &(j,edge) in &buf {
                if parent[j].is_none() {
                    parent[j] = Some((i,edge));
                    queue.push_back(j);
                }
            }
        }
        (order,parent)
    }

    pub fn bfs(&mut self, id: u64, d: Direction) -> io::Result<Vec<u64>> {
        let i = self.graph.position(id)?;
        Ok(self.search(i,d,None).0)
    }

    pub fn shortest_path(&mut self, from: u64, to: u64) -> io::Result<Option<Path>> {
        let start = self.graph.position(from)?;
        let mut i = self.graph.position(to)?;
        let (_,parent) = self.search(start,Direction::Out,Some(i));
        let mut vertices = vec![to];
        let mut edges = Vec::new();
        while i != start {
            let Some((prev,edge)) = parent[i] else { return Ok(None); };
            vertices.push(self.graph.vertices[prev].id);
            edges.push(edge);
            i = prev;
        }
        vertices.reverse();
        edges.reverse();
        Ok(Some(Path { vertices,edges }))
    }

    pub fn dfs(&mut self, id: u64, d: Direction) -> io::Result<Vec<u64>> {
        let mut stack = vec![self.graph.position(id)?];
        let mut seen = vec![false;self.graph.vertices.len()];
        let mut order = Vec::new();
        let mut buf = Vec::new();
        while let Some(i) = stack.pop() {
            if seen[i] { continue; }
            seen[i] = true;
            order.push(self.graph.vertices[i].id);
            self.neighbors(i,d,&mut buf);
            stack.extend(buf.iter().rev().map(|&(j,_)| j).filter(|&j| !seen[j]));
        }
        Ok(order)
    }

    /// Kahn's algorithm counts every parallel edge separately.
    pub fn has_cycle(&mut self) -> bool {
        let mut degree = vec![0usize;self.graph.vertices.len()];
        for e in &self.graph.edges { degree[self.graph.position(e.dst).unwrap()] += 1; }
        let mut queue: VecDeque<_> = (0..degree.len()).filter(|&i| degree[i]==0).collect();
        let mut left = degree.len();
        let mut buf = Vec::new();
        while let Some(i) = queue.pop_front() {
            left -= 1;
            self.neighbors(i,Direction::Out,&mut buf);
            for &(j,_) in &buf {
                degree[j] -= 1;
                if degree[j]==0 { queue.push_back(j); }
            }
        }
        left != 0
    }

    pub fn weak_components(&mut self) -> Vec<Vec<u64>> {
        let mut seen = vec![false;self.graph.vertices.len()];
        let mut groups = Vec::new();
        let mut buf = Vec::new();
        for root in 0..seen.len() {
            if seen[root] { continue; }
            seen[root] = true;
            let mut stack = vec![root];
            let mut group = Vec::new();
            while let Some(i) = stack.pop() {
                group.push(self.graph.vertices[i].id);
                for d in [Direction::Out,Direction::In] {
                    self.neighbors(i,d,&mut buf);
                    for &(j,_) in &buf {
                        if !seen[j] { seen[j] = true; stack.push(j); }
                    }
                }
            }
            group.sort_unstable();
            groups.push(group);
        }
        groups
    }

    pub fn degrees(&mut self) -> Vec<Degree> {
        let n = self.graph.vertices.len();
        let mut marks = vec![n;n];
        let mut buf = Vec::new();
        let mut result = Vec::new();
        for i in 0..n {
            let mut distinct = 0;
            let mut counts = [0;2];
            for (k,d) in [Direction::In,Direction::Out].into_iter().enumerate() {
                self.neighbors(i,d,&mut buf);
                counts[k] = buf.len();
                for &(j,_) in &buf {
                    if j != i && marks[j]!=i { marks[j]=i; distinct+=1; }
                }
            }
            result.push(Degree { vertex:self.graph.vertices[i].id, incoming:counts[0],
                outgoing:counts[1], centrality:distinct as f64 / (n-1).max(1) as f64 });
        }
        result
    }

    /// Deterministic asynchronous label propagation on the undirected multigraph.
    pub fn communities(&mut self, limit: usize) -> io::Result<Communities> {
        if !(1..=1024).contains(&limit) { return Err(bad()); }
        let mut labels: Vec<_> = self.graph.vertices.iter().map(|v| v.id).collect();
        let mut buf = Vec::new();
        let mut passes = 0;
        let mut converged = labels.is_empty();
        while passes < limit && !converged {
            passes += 1;
            converged = true;
            for i in 0..labels.len() {
                let mut votes = BTreeMap::new();
                for d in [Direction::Out,Direction::In] {
                    self.neighbors(i,d,&mut buf);
                    for &(j,_) in &buf {
                        if j != i { *votes.entry(labels[j]).or_insert(0usize) += 1; }
                    }
                }
                let mut best = labels[i];
                let mut max = votes.get(&best).copied().unwrap_or(0);
                for (label,count) in votes {
                    if count > max { best = label; max = count; }
                }
                if best != labels[i] { labels[i]=best; converged=false; }
            }
        }
        let mut groups: BTreeMap<_,Vec<u64>> = BTreeMap::new();
        for (label,v) in labels.into_iter().zip(&self.graph.vertices) {
            groups.entry(label).or_default().push(v.id);
        }
        Ok(Communities { groups:groups.into_values().collect(), passes, converged })
    }
}
