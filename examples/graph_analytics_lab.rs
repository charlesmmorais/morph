//! EXP-010. Synthetic organizations, six known groups of ten, three cross-link densities.
use morph_format::graph::*;
use std::{collections::BTreeMap,io};

fn attrs(label:&str) -> Attributes { Attributes { label:label.into(),properties:vec![] } }

fn ari(groups: &[Vec<u64>], truth: &BTreeMap<u64,u64>) -> f64 {
    let pairs = |n: usize| (n*n.saturating_sub(1)/2) as f64;
    let mut within = 0.0;
    let mut predicted = 0.0;
    for group in groups {
        predicted += pairs(group.len());
        let mut counts = [0;6];
        for id in group { counts[truth[id] as usize] += 1; }
        within += counts.into_iter().map(pairs).sum::<f64>();
    }
    let actual = 6.0*pairs(10);
    let expected = actual*predicted/pairs(60);
    (within-expected)/(0.5*(actual+predicted)-expected)
}

fn main() -> io::Result<()> {
    println!("cross,permutation,edges,method,groups,ari,passes,converged,modularity");
    for cross in [1u64,5,10] {
        for permutation in [1u64,17,37] {
            let id = |i:u64| i*permutation%60+1;
            let truth:BTreeMap<_,_> = (0..60).map(|i| (id(i),i/10)).collect();
            let vertices = (0..60).map(|i| Vertex {id:id(i),attrs:attrs("company")}).collect();
            let mut edges = Vec::new();
            for i in 0..60 {
                for j in 0..60 {
                    if (i/10==j/10 && i!=j) ||
                        (j/10==(i/10+1)%6 && (j%10+10-i%10)%10<cross) {
                        edges.push(Edge {id:edges.len() as u64+1,src:id(i),dst:id(j),attrs:attrs("supply")});
                    }
                }
            }
            let m = edges.len();
            let g = Graph::new(vertices,edges)?;
            let net = g.network();
            let l = net.louvain(100)?;
            assert!(l.converged);
            let score = ari(&l.groups,&truth);
            if cross==1 { assert!((score-1.0).abs()<1e-10); }
            assert_eq!(net.strong_components().len(),1);
            assert_eq!(net.circular_edges().len(),m);
            let ranks = net.pagerank(0.85,1e-12,100)?;
            assert!(ranks.converged && ranks.scores.iter().all(|(_,x)| (x-1.0/60.0).abs()<1e-10));
            let labels = Reader::build(g,Layout::EdgeList).analytics().communities(100)?;
            println!("{cross},{permutation},{m},louvain,{},{score:.6},{},{},{:.6}",
                l.groups.len(),l.passes,l.converged,l.modularity);
            println!("{cross},{permutation},{m},labels,{},{:.6},{},{},",
                labels.groups.len(),ari(&labels.groups,&truth),labels.passes,labels.converged);
        }
    }
    Ok(())
}
