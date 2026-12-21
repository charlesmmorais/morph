//! Read-only analysis of a validated MORPH012 catalog.
use super::{bad, Graph, Path, Value};
use std::{cmp::Reverse, collections::{BTreeMap, BinaryHeap, VecDeque}, io};

pub struct Network<'a> {
    graph: &'a Graph,
    out: Vec<Vec<(usize,usize)>>,
    incoming: Vec<Vec<usize>>,
}

#[derive(Debug)]
pub struct Rank {
    pub scores: Vec<(u64,f64)>,
    pub iterations: usize,
    pub residual: f64,
    pub converged: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct WeightedPath { pub cost: u128, pub path: Path }

#[derive(Debug)]
pub struct Partition {
    pub groups: Vec<Vec<u64>>,
    pub modularity: f64,
    pub levels: usize,
    pub passes: usize,
    pub converged: bool,
}

#[derive(Debug)]
pub struct Patterns {
    pub loops: Vec<u64>,
    pub parallel: Vec<(u64,u64,usize)>,
    pub reciprocal: Vec<(u64,u64)>,
    pub high_degree: Vec<(u64,usize)>,
    pub upper_fence: f64,
}

impl Graph {
    /// Build once and reuse for multiple analyses. No changes to the stored indexes.
    pub fn network(&self) -> Network<'_> {
        let mut out = vec![Vec::new();self.vertices.len()];
        let mut incoming = vec![Vec::new();self.vertices.len()];
        for (k,e) in self.edges.iter().enumerate() {
            let i = self.position(e.src).expect("validated source");
            let j = self.position(e.dst).expect("validated destination");
            out[i].push((j,k));
            incoming[j].push(i);
        }
        Network { graph:self, out, incoming }
    }
}

impl Network<'_> {
    fn id(&self, i: usize) -> u64 { self.graph.vertices[i].id }

    pub fn pagerank(&self, damping: f64, tolerance: f64, limit: usize) -> io::Result<Rank> {
        if !(0.0..1.0).contains(&damping) || !tolerance.is_finite() || tolerance <= 0.0
            || !(1..=10000).contains(&limit) { return Err(bad()); }
        let n = self.out.len();
        if n == 0 { return Ok(Rank { scores:vec![], iterations:0, residual:0.0, converged:true }); }
        let mut rank = vec![1.0/n as f64;n];
        let mut next = vec![0.0;n];
        let mut residual = f64::INFINITY;
        let mut iterations = 0;
        while residual > tolerance && iterations < limit {
            let sinks: f64 = self.out.iter().zip(&rank)
                .filter_map(|(row,&x)| row.is_empty().then_some(x)).sum();
            next.fill((1.0-damping+damping*sinks)/n as f64);
            for (i,row) in self.out.iter().enumerate() {
                if row.is_empty() { continue; }
                let share = damping*rank[i]/row.len() as f64;
                for &(j,_) in row { next[j] += share; }
            }
            residual = rank.iter().zip(&next).map(|(a,b)| (a-b).abs()).sum();
            std::mem::swap(&mut rank,&mut next);
            iterations += 1;
        }
        let scores = rank.into_iter().enumerate().map(|(i,x)| (self.id(i),x)).collect();
        Ok(Rank { scores, iterations, residual, converged:residual<=tolerance })
    }

    /// Strict nonnegative integer weights. Reject invalid edges even outside the search.
    pub fn dijkstra(&self, from: u64, to: u64, key: &str) -> io::Result<Option<WeightedPath>> {
        let start = self.graph.position(from)?;
        let goal = self.graph.position(to)?;
        if key.is_empty() { return Err(bad()); }
        let weights: Vec<u128> = self.graph.edges.iter().map(|e| {
            let p = &e.attrs.properties;
            match p.binary_search_by(|(name,_)| name.as_str().cmp(key)).ok().map(|i| &p[i].1) {
                Some(Value::Integer(w)) if *w >= 0 => Ok(*w as u128),
                _ => Err(io::Error::new(io::ErrorKind::InvalidInput,
                    format!("edge {} requires a nonnegative integer weight",e.id))),
            }
        }).collect::<io::Result<_>>()?;
        let mut distance = vec![u128::MAX;self.out.len()];
        let mut parent = vec![None;self.out.len()];
        distance[start] = 0;
        let mut queue = BinaryHeap::from([Reverse((0u128,start))]);
        while let Some(Reverse((cost,i))) = queue.pop() {
            if cost != distance[i] { continue; }
            if i == goal { break; }
            for &(j,k) in &self.out[i] {
                let alt = cost+weights[k];
                if alt < distance[j] {
                    distance[j] = alt;
                    parent[j] = Some((i,self.graph.edges[k].id));
                    queue.push(Reverse((alt,j)));
                }
            }
        }
        if distance[goal] == u128::MAX { return Ok(None); }
        let mut vertices = vec![to];
        let mut edges = Vec::new();
        let mut i = goal;
        while i != start {
            let (j,edge) = parent[i].ok_or_else(bad)?;
            edges.push(edge);
            vertices.push(self.id(j));
            i = j;
        }
        vertices.reverse();
        edges.reverse();
        Ok(Some(WeightedPath { cost:distance[goal], path:Path { vertices,edges } }))
    }

    /// Directed, unweighted Brandes. Count parallel shortest paths separately.
    /// Store logarithmic path counts to avoid overflowing on layered multigraphs.
    pub fn betweenness(&self) -> Vec<(u64,f64)> {
        let n = self.out.len();
        let mut scores = vec![0.0;n];
        let mut dist = vec![usize::MAX;n];
        let mut logs = vec![f64::NEG_INFINITY;n];
        let mut dependency = vec![0.0;n];
        let mut order = Vec::with_capacity(n);
        for s in 0..n {
            dist.fill(usize::MAX);
            logs.fill(f64::NEG_INFINITY);
            dependency.fill(0.0);
            order.clear();
            dist[s] = 0;
            logs[s] = 0.0;
            let mut queue = VecDeque::from([s]);
            while let Some(v) = queue.pop_front() {
                order.push(v);
                for &(w,_) in &self.out[v] {
                    if dist[w] == usize::MAX {
                        dist[w] = dist[v]+1;
                        queue.push_back(w);
                    }
                    if dist[w] == dist[v]+1 {
                        let (a,b) = (logs[w],logs[v]);
                        logs[w] = a.max(b)+(-(a-b).abs()).exp().ln_1p();
                    }
                }
            }
            for &w in order.iter().rev() {
                for &v in &self.incoming[w] {
                    if dist[v] != usize::MAX && dist[v]+1 == dist[w] {
                        dependency[v] += (logs[v]-logs[w]).exp()*(1.0+dependency[w]);
                    }
                }
                if w != s { scores[w] += dependency[w]; }
            }
        }
        scores.into_iter().enumerate().map(|(i,x)| (self.id(i),x)).collect()
    }

    fn labels(&self) -> Vec<usize> {
        let n = self.out.len();
        let mut seen = vec![false;n];
        let mut order = Vec::new();
        for s in 0..n {
            if seen[s] { continue; }
            seen[s] = true;
            let mut stack = vec![(s,0)];
            while let Some((i,k)) = stack.pop() {
                if let Some(&(j,_)) = self.out[i].get(k) {
                    stack.push((i,k+1));
                    if !seen[j] { seen[j]=true; stack.push((j,0)); }
                } else { order.push(i); }
            }
        }
        let mut label = vec![n;n];
        for &s in order.iter().rev() {
            if label[s]!=n { continue; }
            label[s]=s;
            let mut stack = vec![s];
            while let Some(i) = stack.pop() {
                for &j in &self.incoming[i] {
                    if label[j]==n { label[j]=s; stack.push(j); }
                }
            }
        }
        label
    }

    fn groups(&self, labels: &[usize]) -> Vec<Vec<u64>> {
        let mut by_label = BTreeMap::<usize,Vec<u64>>::new();
        for (i,&l) in labels.iter().enumerate() { by_label.entry(l).or_default().push(self.id(i)); }
        let mut groups: Vec<_> = by_label.into_values().collect();
        groups.sort_unstable_by_key(|g| g[0]);
        groups
    }

    pub fn strong_components(&self) -> Vec<Vec<u64>> { self.groups(&self.labels()) }

    /// All edge IDs that occur on at least one directed cycle, including loops.
    pub fn circular_edges(&self) -> Vec<u64> {
        let labels = self.labels();
        let mut ids = Vec::new();
        for (i,row) in self.out.iter().enumerate() {
            for &(j,k) in row {
                if labels[i]==labels[j] { ids.push(self.graph.edges[k].id); }
            }
        }
        ids.sort_unstable();
        ids
    }

    /// Descriptive signals only. Degree is raw incoming plus outgoing multiplicity.
    pub fn patterns(&self) -> Patterns {
        let mut pairs = BTreeMap::new();
        let mut loops = Vec::new();
        for e in &self.graph.edges {
            if e.src == e.dst { loops.push(e.id); }
            *pairs.entry((e.src,e.dst)).or_insert(0usize) += 1;
        }
        let mut parallel = Vec::new();
        let mut reciprocal = Vec::new();
        for (&(a,b),&count) in &pairs {
            if count > 1 { parallel.push((a,b,count)); }
            if a<b && pairs.contains_key(&(b,a)) { reciprocal.push((a,b)); }
        }
        let degrees: Vec<_> = self.out.iter().zip(&self.incoming).map(|(a,b)| a.len()+b.len()).collect();
        let mut sorted = degrees.clone();
        sorted.sort_unstable();
        let k = sorted.len().saturating_sub(1);
        let quartile = |p| sorted.get(k*p/4).copied().unwrap_or(0) as f64;
        let upper_fence = quartile(3)+1.5*(quartile(3)-quartile(1));
        let high_degree = degrees.into_iter().enumerate()
            .filter_map(|(i,d)| (d as f64 > upper_fence).then_some((self.id(i),d))).collect();
        Patterns { loops, parallel, reciprocal, high_degree, upper_fence }
    }
}

type Matrix = Vec<BTreeMap<usize,i64>>;

impl Network<'_> {
    /// Multilevel Louvain at resolution 1. Each arc supplies one undirected vote.
    /// Exclude input loops, but retain contracted internal weights on the diagonal.
    pub fn louvain(&self, max_passes: usize) -> io::Result<Partition> {
        if !(1..=1024).contains(&max_passes) { return Err(bad()); }
        let n = self.out.len();
        let mut matrix: Matrix = vec![BTreeMap::new();n];
        let mut volume = 0i64;
        for (i,row) in self.out.iter().enumerate() {
            for &(j,_) in row {
                if i!=j {
                    *matrix[i].entry(j).or_default() += 1;
                    *matrix[j].entry(i).or_default() += 1;
                    volume += 2;
                }
            }
        }
        let mut membership: Vec<usize> = (0..n).collect();
        let (mut levels,mut passes) = (0,0);
        let mut converged = volume==0;
        let mut modularity = 0.0;
        while !converged && passes < max_passes {
            levels += 1;
            let size = matrix.len();
            let degree: Vec<i64> = matrix.iter().map(|r| r.values().sum()).collect();
            let mut total = degree.clone();
            let mut labels: Vec<usize> = (0..size).collect();
            let mut stable = false;
            while !stable && passes < max_passes {
                passes += 1;
                stable = true;
                for i in 0..size {
                    let old = labels[i];
                    let mut links = BTreeMap::<usize,i64>::new();
                    for (&j,&w) in &matrix[i] {
                        if i!=j { *links.entry(labels[j]).or_default() += w; }
                    }
                    total[old] -= degree[i];
                    let score = |c:usize,w:i64| volume*w-degree[i]*total[c];
                    let mut best = old;
                    let mut gain = score(old,*links.get(&old).unwrap_or(&0));
                    for (c,w) in links {
                        let candidate = score(c,w);
                        if candidate > gain { gain=candidate; best=c; }
                    }
                    total[best] += degree[i];
                    labels[i]=best;
                    if best!=old { stable=false; }
                }
            }
            let mut dense = BTreeMap::new();
            for label in &mut labels {
                let next = dense.len();
                *label = *dense.entry(*label).or_insert(next);
            }
            for m in &mut membership { *m = labels[*m]; }
            let mut next: Matrix = vec![BTreeMap::new();dense.len()];
            for (i,row) in matrix.iter().enumerate() {
                for (&j,&w) in row {
                    *next[labels[i]].entry(labels[j]).or_default() += w;
                }
            }
            modularity = next.iter().enumerate().map(|(i,row)| {
                let fraction = row.values().sum::<i64>() as f64 / volume as f64;
                *row.get(&i).unwrap_or(&0) as f64 / volume as f64 - fraction*fraction
            }).sum();
            converged = stable && next.len()==size;
            matrix = next;
        }
        Ok(Partition { groups:self.groups(&membership), modularity, levels, passes, converged })
    }
}
