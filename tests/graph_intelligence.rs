use morph_format::{graph::*,identity};
use std::io;

fn attrs() -> Attributes { Attributes { label:"x".into(),properties:vec![] } }

fn graph(n: u64, pairs: &[(u64,u64)]) -> Graph {
    let vertices = (1..=n).map(|id| Vertex {id,attrs:attrs()}).collect();
    let edges = pairs.iter().enumerate().map(|(i,&(src,dst))|
        Edge {id:i as u64+1,src,dst,attrs:attrs()}).collect();
    Graph::new(vertices,edges).unwrap()
}

fn sample() -> Graph {
    graph(7,&[(1,3),(1,2),(2,3),(3,1),(3,6),(4,5),(4,6),(5,6),(6,4)])
}

#[test]
fn deterministic_results_in_all_layouts() -> io::Result<()> {
    for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        let mut a = Reader::build(sample(),layout).analytics();
        assert_eq!(a.bfs(1,Direction::Out)?,[1,3,2,6,4,5]);
        assert_eq!(a.dfs(1,Direction::Out)?,[1,3,6,4,5,2]);
        assert_eq!(a.bfs(1,Direction::In)?,[1,3,2]);
        assert_eq!(a.shortest_path(1,5)?,Some(Path {
            vertices:vec![1,3,6,4,5],edges:vec![1,5,9,6],
        }));
        assert_eq!(a.shortest_path(5,1)?,None);
        assert_eq!(a.shortest_path(7,7)?.unwrap().vertices,[7]);
        assert!(a.has_cycle());
        assert_eq!(a.weak_components(),[vec![1,2,3,4,5,6],vec![7]]);
        assert!(!a.communities(1)?.converged);
        let c = a.communities(10)?;
        assert!(c.converged);
        assert_eq!(c.groups,[vec![1,2,3],vec![4,5,6],vec![7]]);
        assert_eq!(a.degrees()[2].centrality,0.5);
    }
    Ok(())
}

#[test]
fn parallel_edges_loops_and_sparse_ids() -> io::Result<()> {
    let mut a = Reader::build(graph(2,&[(1,2),(1,2)]),Layout::Csr).analytics();
    assert!(!a.has_cycle());
    assert_eq!(a.shortest_path(1,2)?.unwrap().edges,[1]);
    let g = Graph::new(vec![Vertex{id:9,attrs:attrs()},Vertex{id:u64::MAX,attrs:attrs()}],
        vec![Edge{id:90,src:9,dst:9,attrs:attrs()},
             Edge{id:91,src:9,dst:u64::MAX,attrs:attrs()},
             Edge{id:92,src:9,dst:u64::MAX,attrs:attrs()}])?;
    let mut a = Reader::build(g,Layout::Csc).analytics();
    assert_eq!(a.degrees()[0],Degree { vertex:9,incoming:1,outgoing:3,centrality:1.0 });
    assert_eq!(a.dfs(u64::MAX,Direction::In)?,[u64::MAX,9]);
    assert!(a.has_cycle());
    Ok(())
}

#[test]
fn empty_invalid_and_singleton() -> io::Result<()> {
    let mut a = Reader::build(graph(0,&[]),Layout::EdgeList).analytics();
    assert!(a.communities(1)?.groups.is_empty());
    assert!(a.communities(0).is_err() && a.communities(1025).is_err());
    assert!(a.weak_components().is_empty() && a.degrees().is_empty());
    assert!(!a.has_cycle());
    assert!(a.bfs(1,Direction::In).is_err() && a.dfs(1,Direction::Out).is_err());
    assert!(a.shortest_path(1,2).is_err() && a.incident(0,Direction::Out).is_err());
    let mut a = Reader::build(graph(1,&[(1,1)]),Layout::EdgeList).analytics();
    assert_eq!(a.degrees()[0].centrality,0.0);
    assert!(a.has_cycle());
    Ok(())
}

#[test]
fn lazy_indexes_observation_windows_and_reopen() -> io::Result<()> {
    let g = sample();
    let id = identity::logical_id(&g)?;
    for original in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        for (d,layout) in [(Direction::Out,Layout::Csr),(Direction::In,Layout::Csc)] {
            let mut a = Reader::build(g.clone(),original).analytics();
            let size = 4*(7+1+9);
            assert_eq!(a.index_bytes(),if original==Layout::EdgeList {0} else {size});
            a.prepare(Direction::Out);
            a.prepare(Direction::In);
            assert_eq!(a.index_bytes(),2*size);
            assert_eq!(a.workload(),Workload::default());
            for v in 1..=7 { a.incident(v,d)?; }
            assert_eq!(a.workload().recommend(original,7),original);
            a.reset_workload();
            assert_eq!(a.workload(),Workload::default());
            a.bfs(1,d)?;
            let r = a.into_adapted(1);
            assert_eq!(r.layout(),layout);
            let data = r.encode()?;
            assert_eq!(data,Reader::build(g.clone(),layout).encode()?);
            assert_eq!(Reader::open(&data,id)?.graph(),&g);
        }
    }
    Ok(())
}

#[test]
fn all_three_vertex_digraphs_against_floyd_warshall() -> io::Result<()> {
    for mask in 0..512 {
        let mut dist = [[99usize;3];3];
        let mut pairs = Vec::new();
        for i in 0..3 { for j in 0..3 {
            if mask & (1<<(3*i+j)) != 0 {
                dist[i][j]=1;
                pairs.push((i as u64+1,j as u64+1));
            }
        }}
        // Positive-length distances expose cycles on the diagonal.
        for k in 0..3 { for i in 0..3 { for j in 0..3 {
            dist[i][j]=dist[i][j].min(dist[i][k]+dist[k][j]);
        }}}
        let mut a = Reader::build(graph(3,&pairs),Layout::EdgeList).analytics();
        assert_eq!(a.has_cycle(),(0..3).any(|i| dist[i][i]<99));
        for i in 0..3 {
            let v = i as u64+1;
            let mut bfs = a.bfs(v,Direction::Out)?;
            let mut dfs = a.dfs(v,Direction::Out)?;
            bfs.sort_unstable();
            dfs.sort_unstable();
            let reachable:Vec<_> = (0..3).filter(|&j| i==j || dist[i][j]<99)
                .map(|j| j as u64+1).collect();
            assert_eq!(bfs,reachable);
            assert_eq!(dfs,reachable);
            for j in 0..3 {
                let path = a.shortest_path(v,j as u64+1)?;
                let len = if i==j {0} else {dist[i][j]};
                assert_eq!(path.map(|p| p.edges.len()),(len<99).then_some(len));
            }
        }
    }
    Ok(())
}
