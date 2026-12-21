use morph_format::{graph::*,identity};
use std::io;

fn attrs() -> Attributes { Attributes {label:"company".into(),properties:vec![]} }

fn graph(n:u64, arcs:&[(u64,u64,i64)]) -> Graph {
    let vs = (1..=n).map(|id| Vertex {id,attrs:attrs()}).collect();
    let es = arcs.iter().enumerate().map(|(i,&(src,dst,w))| Edge {
        id:i as u64+1,src,dst,attrs:Attributes {
            label:"supply".into(),properties:vec![("cost".into(),Value::Integer(w))],
        },
    }).collect();
    Graph::new(vs,es).unwrap()
}

fn near(a:f64,b:f64) { assert!((a-b).abs()<1e-9,"{a} != {b}"); }

#[test]
fn sink_and_termination() -> io::Result<()> {
    let g = graph(2,&[(1,2,1)]);
    let net = g.network();
    let r = net.pagerank(0.85,1e-13,200)?;
    assert!(r.converged);
    near(r.scores[0].1,1.0/2.85);
    near(r.scores[1].1,1.85/2.85);
    assert!(!net.pagerank(0.85,1e-13,1)?.converged);
    for d in [f64::NAN,-0.1,1.0] { assert!(net.pagerank(d,1e-8,100).is_err()); }
    assert!(net.pagerank(0.85,f64::INFINITY,2).is_err());
    assert!(net.pagerank(0.85,1e-10,0).is_err());
    Ok(())
}

#[test]
fn parallel_weights_large_sums_and_validation() -> io::Result<()> {
    let g = graph(5,&[(1,2,9),(1,3,2),(3,2,0),(2,4,3),(1,3,2)]);
    let n = g.network();
    let p = n.dijkstra(1,4,"cost")?.unwrap();
    assert_eq!((p.cost,p.path.vertices,p.path.edges),(5,vec![1,3,2,4],vec![2,3,4]));
    assert_eq!(n.dijkstra(4,1,"cost")?,None);
    assert_eq!(n.dijkstra(5,5,"cost")?.unwrap().cost,0);
    assert!(n.dijkstra(0,2,"cost").is_err());
    assert!(n.dijkstra(1,4,"missing").is_err());
    assert!(graph(3,&[(2,3,-1)]).network().dijkstra(1,1,"cost").is_err());
    let g = graph(4,&[(1,2,i64::MAX),(2,3,i64::MAX),(3,4,i64::MAX)]);
    assert_eq!(g.network().dijkstra(1,4,"cost")?.unwrap().cost,3*i64::MAX as u128);
    Ok(())
}

#[test]
fn brandes_parallel_and_long_chain() {
    let g = graph(4,&[(1,2,1),(1,2,1),(1,3,1),(2,4,1),(3,4,1)]);
    let b = g.network().betweenness();
    near(b[1].1,2.0/3.0);
    near(b[2].1,1.0/3.0);
    let arcs: Vec<_> = (1..=160).flat_map(|i| std::iter::repeat_n((i,i+1,1),100)).collect();
    let g = graph(161,&arcs);
    let b = g.network().betweenness();
    assert!((b[80].1-6400.0).abs()<1e-5);
}

#[test]
fn components_and_patterns_are_separate() {
    let g = graph(9,&[(1,2,1),(2,1,1),(1,2,1),(2,3,1),(3,4,1),(4,5,1),(5,3,1),(6,6,1)]);
    let net = g.network();
    assert_eq!(net.strong_components(),[vec![1,2],vec![3,4,5],vec![6],vec![7],vec![8],vec![9]]);
    assert_eq!(net.circular_edges(),[1,2,3,5,6,7,8]);
    let p = net.patterns();
    assert_eq!(p.loops,[8]);
    assert_eq!(p.parallel,[(1,2,2)]);
    assert_eq!(p.reciprocal,[(1,2)]);
    let star = graph(9,&(2..=9).map(|i| (1,i,1)).collect::<Vec<_>>());
    assert_eq!(star.network().patterns().high_degree,[(1,8)]);
}

#[test]
fn multilevel_and_modularity() -> io::Result<()> {
    let g = graph(7,&[(1,2,1),(2,3,1),(3,1,1),(3,4,1),(4,5,1),(5,6,1),(6,4,1),(7,7,1)]);
    let id = identity::logical_id(&g)?;
    for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        let reader = Reader::build(g.clone(),layout);
        let net = reader.graph().network();
        let p = net.louvain(100)?;
        assert_eq!(p.groups,[vec![1,2,3],vec![4,5,6],vec![7]]);
        near(p.modularity,6.0/7.0-0.5);
        assert!(p.levels>=2 && p.converged);
        assert!(!net.louvain(1)?.converged);
        assert_eq!(identity::logical_id(reader.graph())?,id);
    }
    let path = graph(16,&(1..16).map(|i| (i,i+1,1)).collect::<Vec<_>>());
    let p = path.network().louvain(100)?;
    assert!(p.levels>=3 && p.converged);
    Ok(())
}

#[test]
fn empty_and_isolates() -> io::Result<()> {
    let g = graph(0,&[]);
    let net = g.network();
    assert!(net.strong_components().is_empty());
    assert!(net.circular_edges().is_empty());
    assert!(net.betweenness().is_empty());
    assert!(net.pagerank(0.8,0.01,5)?.scores.is_empty());
    assert!(net.patterns().high_degree.is_empty());
    assert!(net.louvain(0).is_err());
    let g = graph(3,&[]);
    let p = g.network().louvain(1)?;
    assert!(p.converged && p.groups.len()==3 && p.modularity==0.0);
    Ok(())
}

#[test]
fn exhaustive_three_vertices() -> io::Result<()> {
    for mask in 0..512 {
        let mut d = [[999usize;3];3];
        let mut arcs = Vec::new();
        for i in 0..3 {
            d[i][i]=0;
            for j in 0..3 {
                if mask & (1<<(3*i+j))!=0 {
                    let cost = (i+2*j)%4;
                    arcs.push((i as u64+1,j as u64+1,cost as i64));
                    d[i][j]=d[i][j].min(cost);
                }
            }
        }
        for k in 0..3 { for i in 0..3 { for j in 0..3 {
            d[i][j]=d[i][j].min(d[i][k]+d[k][j]);
        }}}
        let g = graph(3,&arcs);
        let net = g.network();
        let groups = net.strong_components();
        let circular = net.circular_edges();
        for (k,&(a,b,_)) in arcs.iter().enumerate() {
            assert_eq!(circular.contains(&(k as u64+1)),d[b as usize-1][a as usize-1]<999);
        }
        for i in 0..3 { for j in 0..3 {
            let (a,b)=(i as u64+1,j as u64+1);
            let p = net.dijkstra(a,b,"cost")?;
            assert_eq!(p.map(|p| p.cost),(d[i][j]<999).then_some(d[i][j] as u128));
            assert_eq!(groups.iter().any(|g| g.contains(&a)&&g.contains(&b)),d[i][j]<999 && d[j][i]<999);
        }}
    }
    Ok(())
}
