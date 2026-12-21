use morph_format::{graph::*,identity};
use serde_json::json;
use std::io;

fn fixture(layout:Layout) -> Reader {
    let vertices = ["A","B","D'Água","D"].into_iter().enumerate().map(|(i,name)| Vertex {
        id:i as u64+1,attrs:Attributes{label:"Empresa".into(),properties:vec![
            ("nome".into(),Value::Text(name.into())),("ativo".into(),Value::Bool(i!=3))]},
    }).collect();
    let edges = [(1,2,40),(1,3,25),(2,3,60),(3,4,35),(4,2,10)].into_iter()
        .enumerate().map(|(i,(src,dst,x))| Edge {id:10+i as u64,src,dst,
            attrs:Attributes {label:"PARTICIPA".into(),properties:vec![
                ("percentual".into(),Value::Integer(x))]}}).collect();
    Reader::build(Graph::new(vertices,edges).unwrap(),layout)
}

#[test]
fn ownership_query() -> io::Result<()> {
    let text = "MATCH (a:Empresa)-[r:PARTICIPA]->(b:Empresa)
                WHERE r.percentual > 25 RETURN a.nome, b.nome, r.percentual";
    for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        let r=fixture(layout);
        let before=r.encode()?;
        let out=r.query(text)?;
        assert_eq!(out.columns,["a.nome","b.nome","r.percentual"]);
        assert_eq!(json!(out.rows),json!([["A","B",40],["B","D'Água",60],["D'Água","D",35]]));
        assert_eq!(out.matched,3);
        assert_eq!(out.inspected,5);
        assert_eq!(r.encode()?,before);
    }
    Ok(())
}

#[test]
fn directed_paths_mixed_arrows_and_cycles() -> io::Result<()> {
    for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        let r=fixture(layout);
        let q=r.query("MATCH (a)-[:PARTICIPA*1..3]->(b) WHERE ID(a)=1 AND ID(b)=4 RETURN PATH(), EDGES(), LENGTH()")?;
        assert_eq!(json!(q.rows),json!([[[1,2,3,4],[10,12,13],3],[[1,3,4],[11,13],2]]));
        let q=r.query("MATCH (a)<-[e]-(b)<-[f]-(c) WHERE ID(a)=4 RETURN PATH(), ID(e), ID(f)")?;
        assert_eq!(json!(q.rows),json!([[[4,3,1],13,11],[[4,3,2],13,12]]));
        let q=r.query("MATCH (a)-[]->(b)<-[]-(c) WHERE ID(a)=1 RETURN PATH()")?;
        assert_eq!(json!(q.rows),json!([[[1,2,4]],[[1,3,2]]]));
        assert_eq!(r.query("MATCH (a)-[*3]->(b) WHERE ID(a)=2 AND ID(b)=2 RETURN PATH()")?.matched,1);
        assert_eq!(r.query("MATCH (a)-[*4]->(b) WHERE ID(a)=2 RETURN PATH()")?.matched,0);
    }
    Ok(())
}

#[test]
fn grouped_nulls_aggregates_and_limits() -> io::Result<()> {
    let r=fixture(Layout::Csr);
    let q=r.query("MATCH (a)-[r]->(b) RETURN ID(a) AS owner, COUNT(*), SUM(r.percentual), MIN(r.percentual), MAX(r.percentual), AVG(r.percentual) LIMIT 1")?;
    assert_eq!(q.columns[0],"owner");
    assert_eq!(json!(q.rows),json!([[1,2,65,25,40,32.5]]));
    assert!(q.truncated);
    let q=r.query("MATCH (x:Missing) RETURN COUNT(*), SUM(x.qty), AVG(x.qty)")?;
    assert_eq!(json!(q.rows),json!([[0,null,null]]));
    assert!(r.query("MATCH (x:Missing) RETURN x.nome, COUNT(*)")?.rows.is_empty());
    let q=r.query("match (a) where a.ativo = TRUE and a.nome = 'D''Água' AND a.lost IS NULL return LABEL(a), COUNT(a.lost);")?;
    assert_eq!(json!(q.rows),json!([["Empresa",0]]));
    assert!(r.query("MATCH (a) WHERE a.nome=1 RETURN a.nome")?.rows.is_empty());
    assert!(r.query("MATCH (a) WHERE a.nome IS NOT NULL RETURN ID(a) LIMIT 0")?.truncated);
    Ok(())
}

#[test]
fn analytics_match_network() -> io::Result<()> {
    let r=fixture(Layout::Csc);
    let network=r.graph().network();
    let ranks=network.pagerank(0.85,1e-10,200)?;
    let partition=network.louvain(100)?;
    let out=r.query("MATCH (a) WHERE PAGERANK(a)>0.0 RETURN ID(a), PAGERANK(a), LOUVAIN(a)")?;
    assert_eq!(out.rows.len(),4);
    for (row,(id,score)) in out.rows.iter().zip(ranks.scores) {
        let group=partition.groups.iter().find(|g| g.contains(&id)).unwrap();
        assert_eq!(row,&vec![json!(id),json!(score),json!(group[0])]);
    }
    Ok(())
}

#[test]
fn reject_invalid_queries() {
    let r=fixture(Layout::EdgeList);
    for q in ["","MATCH (a) RETURN b.nome","MATCH (a)-[a]->(b) RETURN ID(a)",
        "MATCH (a) RETURN a.nome; DELETE a","MATCH (a) WHERE a.nome='x RETURN ID(a)",
        "MATCH (a)-[*0..2]->(b) RETURN PATH()","MATCH (a)-[*3..2]->(b) RETURN PATH()",
        "MATCH (a)-[*1..9]->(b) RETURN PATH()","MATCH (a)-[r*1..2]->(b) RETURN ID(r)",
        "MATCH (a) RETURN SUM(a.nome)","MATCH (a) RETURN ID(a) LIMIT 10001",
        "MATCH (a)-[e]->(b) RETURN PAGERANK(e)","MATCH (a) RETURN ID(a) ORDER BY ID(a)"] {
        assert!(r.query(q).is_err(),"{q}");
    }
    assert!(r.query(&"a".repeat(16385)).is_err());
}

#[test]
fn exhaustive_two_hop_trails() -> io::Result<()> {
    let attrs=|| Attributes { label:"L".into(),properties:vec![] };
    for mask in 0u64..512 {
        let vs=(1..=3).map(|id| Vertex {id,attrs:attrs()}).collect();
        let es=(0u64..9).filter(|&k| mask&(1<<k)!=0).map(|k| Edge {
            id:k+1,src:k/3+1,dst:k%3+1,attrs:attrs()
        }).collect();
        let g=Graph::new(vs,es)?;
        let mut expected=Vec::new();
        for a in g.edges() {
            for b in g.edges() {
                if a.id!=b.id && a.dst==b.src {
                    expected.push(vec![json!([a.src,a.dst,b.dst]),json!([a.id,b.id])]);
                }
            }
        }
        for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
            let r=Reader::build(g.clone(),layout);
            let out=r.query("MATCH (a)-[*2]->(b) RETURN PATH(), EDGES()")?;
            assert_eq!(out.rows,expected);
        }
    }
    Ok(())
}

#[test]
fn large_ids_and_typed_values() -> io::Result<()> {
    let g=Graph::new(vec![Vertex {id:u64::MAX,attrs:Attributes {label:"X".into(),
        properties:vec![("ref".into(),Value::Reference(42)),("null".into(),Value::Null)]}}],vec![])?;
    let id=identity::logical_id(&g)?;
    let r=Reader::open(&Reader::build(g,Layout::Csc).encode()?,id)?;
    assert_eq!(json!(r.query("MATCH (a) WHERE ID(a) = 18446744073709551615 AND a.null IS NULL RETURN a.ref")?.rows),json!([[{"ref":42}]]));
    assert_eq!(r.query("MATCH (a) WHERE ID(a)=18446744073709551614 RETURN ID(a)")?.matched,0);
    Ok(())
}

#[test]
fn selective_endpoints_and_budgets() -> io::Result<()> {
    let r=fixture(Layout::Csc);
    let out=r.query("MATCH (a)-[r]->(b) WHERE ID(b)=4 RETURN ID(a)")?;
    assert_eq!(out.inspected,1);
    assert_eq!(out.plan,"backward: CSC (ID lookup)");
    assert_eq!(json!(out.rows),json!([[3]]));
    assert_eq!(r.query("MATCH (a)-[]->(b) WHERE ID(a)=90 RETURN ID(b)")?.inspected,0);
    let attrs=|| Attributes{label:"x".into(),properties:vec![]};
    let g=Graph::new(vec![Vertex{id:1,attrs:attrs()}],
        (1..=10).map(|id| Edge{id,src:1,dst:1,attrs:attrs()}).collect())?;
    let r=Reader::build(g,Layout::Csr);
    let err=r.query("MATCH (a)-[*6]->(b) RETURN COUNT(*) LIMIT 1").unwrap_err();
    assert!(err.to_string().contains("match budget"));
    Ok(())
}
