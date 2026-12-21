use morph_format::{graph::{*,storage::*},identity};
use std::{io,fs,path::PathBuf};

struct Temp(PathBuf);
impl Temp {
    fn new(name:&str)->Self {
        Self(std::env::temp_dir().join(format!("morph013-{}-{name}",std::process::id())))
    }
}
impl Drop for Temp {fn drop(&mut self){let _=fs::remove_file(&self.0);}}

fn attrs()->Attributes {
    Attributes{label:"ação".into(),properties:vec![
        ("a".into(),Value::Null),("b".into(),Value::Bool(true)),("c".into(),Value::Integer(-2)),
        ("d".into(),Value::Reference(3)),("e".into(),Value::Text("São Paulo".into()))]}
}
fn graph()->Graph {
    let vs=[1,9,20,u64::MAX].map(|id|Vertex{id,attrs:attrs()}).to_vec();
    let es=[(1,9),(1,9),(9,9),(20,1),(9,20),(1,20)].into_iter().enumerate()
        .map(|(i,(src,dst))|Edge{id:i as u64*4+1,src,dst,attrs:attrs()}).collect();
    Graph::new(vs,es).unwrap()
}

#[test]
fn layout_identity_and_directions()->io::Result<()> {
    let g=graph();
    let mut roots=vec![];
    for size in [1,2,4,6] {
        let f=Temp::new(&format!("size{size}"));
        let receipt=create(&f.0,g.vertices(),6,g.edges().to_vec(),size)?;
        assert_eq!(receipt.mlid,identity::logical_id(&g)?);
        assert!(!roots.contains(&receipt.root));
        roots.push(receipt.root);
        let mut store=Store::open(&f.0,receipt,1)?;
        assert_eq!(store.counts(),(4,6));
        store.audit()?;
        for v in g.vertices() {
            assert_eq!(store.vertex(v.id)?.as_ref(),Some(v));
            for d in [Direction::In,Direction::Out] {
                let mut got=vec![];
                store.visit(v.id,d,|e|{got.push(e);true})?;
                let expected:Vec<_>=g.edges().iter().filter(|e|match d {
                    Direction::In=>e.dst==v.id,Direction::Out=>e.src==v.id}).cloned().collect();
                assert_eq!(got,expected);
            }
        }
        for e in g.edges() {assert_eq!(store.edge(e.id)?.as_ref(),Some(e));}
        assert_eq!(store.visit(1,Direction::Out,|_|false)?,1);
        assert_eq!(store.visit(2,Direction::Out,|_|true)?,0);
        assert!(store.vertex(2)?.is_none());
        for id in [0,2,6,10,22,u64::MAX] {assert!(store.edge(id)?.is_none());}
    }
    Ok(())
}

#[test]
fn empty_and_isolated()->io::Result<()> {
    for n in [0,1] {
        let f=Temp::new(&format!("empty{n}"));
        let g=Graph::new(graph().vertices()[..n].to_vec(),vec![])?;
        let receipt=create(&f.0,g.vertices(),0,[],1)?;
        assert_eq!(receipt.mlid,identity::logical_id(&g)?);
        let mut store=Store::open(&f.0,receipt,2)?;
        store.audit()?;
        assert_eq!(store.visit(1,Direction::In,|_|true)?,0);
    }
    Ok(())
}

#[test]
fn invalid_streams_and_existing_file()->io::Result<()> {
    let f=Temp::new("invalid");
    let g=graph();
    let vs=g.vertices();
    let es=g.edges();
    for (n,edges,size) in [(1,vec![],1),(0,es.to_vec(),1),(6,es.to_vec(),0),
        (2,vec![es[0].clone();2],1),(2,vec![es[1].clone(),es[0].clone()],1)] {
        assert!(create(&f.0,vs,n,edges,size).is_err());
        assert!(!f.0.exists());
    }
    assert!(create(&f.0,&vs[..1],6,es.to_vec(),2).is_err());
    assert!(create(&f.0,&vec![vs[0].clone();2],0,[],1).is_err());
    fs::write(&f.0,b"keep")?;
    assert!(create(&f.0,vs,6,es.to_vec(),2).is_err());
    assert_eq!(fs::read(&f.0)?,b"keep");
    Ok(())
}

#[test]
fn page_boundaries_corruption_and_eviction()->io::Result<()> {
    let f=Temp::new("pages");
    let g=graph();
    let mut es=g.edges().to_vec();
    for e in &mut es {e.attrs.properties.push(("x".into(),Value::Text("q".repeat(65535))));}
    let r=create(&f.0,g.vertices(),6,es.clone(),2)?;
    let mut s=Store::open(&f.0,r,1)?;
    s.audit()?;
    assert_eq!(s.edge(9)?,Some(es[2].clone()));
    assert_eq!(s.cached_pages(),1);
    assert!(s.stats().misses>6);
    drop(s);
    let mut wrong=r; wrong.mlid[0]^=1;
    assert!(Store::open(&f.0,wrong,1).is_err());
    wrong=r;wrong.root[1]^=1;
    assert!(Store::open(&f.0,wrong,1).is_err());
    assert!(Store::open(&f.0,r,0).is_err());
    let original=fs::read(&f.0)?;
    let mut x=original.clone();x[PAGE*2+100]^=1;
    fs::write(&f.0,x)?;
    let mut s=Store::open(&f.0,r,1)?;
    assert!(s.vertex(1)?.is_some());
    assert!(s.edge(9).is_err());
    assert!(s.audit().is_err());
    drop(s);
    for i in [0,original.len()-17,original.len()-1] {
        let mut x=original.clone();x[i]^=1;
        fs::write(&f.0,x)?;
        assert!(Store::open(&f.0,r,1).is_err());
    }
    fs::write(&f.0,&original[..original.len()-1])?;
    assert!(Store::open(&f.0,r,1).is_err());
    Ok(())
}

#[test]
fn disk_matches_memory_and_parallel_segments()->io::Result<()> {
    let f=Temp::new("disk");
    let g=graph();
    let receipt=create(&f.0,g.vertices(),6,g.edges().to_vec(),2)?;
    let reader=Reader::build(g,Layout::Csr);
    for workers in [1,2,4] {
        let mut s=query::DiskSession::open(&f.0,receipt,workers)?;
        for q in [
            "MATCH (a) RETURN ID(a),a.e,a.a,a.b,a.c,a.d",
            "MATCH (a)-[r]->(b) RETURN ID(a),LABEL(r),ID(r),ID(b) LIMIT 5",
            "MATCH (a)-[r]->(b) WHERE ID(b)=9 AND r.c < 0 RETURN PATH(),EDGES()",
            "MATCH (a)<-[]-(b)-[]->(c) WHERE ID(c)=20 RETURN PATH(),EDGES()",
            "MATCH (a)-[*1..3]->(b) WHERE ID(b)=9 AND LENGTH()>=2 RETURN ID(a),ID(b),PATH(),EDGES()",
            "MATCH (a)-[*1..3]->(b) WHERE ID(a)=1 RETURN LENGTH(),COUNT(*)",
            "MATCH (a)-[r]->(b), (a)-[s]->(c) RETURN ID(a),ID(b),ID(c),EDGES()",
            "MATCH (a)-[r]->(b) RETURN ID(b), SUM(r.c),AVG(r.c),MIN(r.c),MAX(r.c),COUNT(*)",
            "MATCH (a)-[r]->(b) WHERE ID(a)=19 RETURN COUNT(*),SUM(r.c)",
            "MATCH (a:missing) RETURN ID(a)",
            "MATCH (a)-[r]->(b) WHERE a.no IS NULL AND b.a IS NULL RETURN EDGES()",
        ] {
            let expected=reader.query(q)?;
            let r=s.query(q)?;
            assert_eq!(r.workers,workers.min(if q.contains("-[") {3} else {4}));
            let o=r.output;
            assert_eq!((o.columns,o.rows,o.matched,o.truncated),
                (expected.columns,expected.rows,expected.matched,expected.truncated),"{q}");
        }
        assert!(s.query("MATCH (a) RETURN PAGERANK(a)").is_err());
        assert!(s.query("MATCH (a) RETURN LOUVAIN(a)").is_err());
    }
    Ok(())
}

#[test]
fn disk_index_identity_and_types()->io::Result<()> {
    let f=Temp::new("sidecar");
    let g=graph();
    let r=create(&f.0,g.vertices(),6,g.edges().to_vec(),1)?;
    let mut s=query::DiskSession::open(&f.0,r,1)?;
    for (key,literal) in [("c","-2"),("b","true"),("e","'São Paulo'")] {
        let idx=Temp::new(&format!("ix-{key}"));
        let hash=s.build_index(key,&idx.0)?;
        let mut t=query::DiskSession::open(&f.0,r,2)?;
        t.attach_index(&idx.0,hash)?;
        let q=format!("MATCH (v) WHERE v.{key}={literal} RETURN ID(v)");
        let out=t.query(&q)?.output;
        assert_eq!(out.rows,s.query(&q)?.output.rows);
        assert!(out.plan.contains("index "));
        assert_eq!(out.matched,4);
        assert!(t.attach_index(&idx.0,[0;32]).is_err());
        let other=Temp::new(&format!("other-{key}"));
        let r2=create(&other.0,g.vertices(),0,[],1)?;
        assert!(query::DiskSession::open(&other.0,r2,1)?.attach_index(&idx.0,hash).is_err());
        fs::write(&idx.0,b"truncated")?;
        assert!(t.attach_index(&idx.0,hash).is_err());
    }
    Ok(())
}

#[test]
fn disk_direction_workers_and_corruption()->io::Result<()> {
    let f=Temp::new("direction");
    let g=graph();
    let r=create(&f.0,g.vertices(),6,g.edges().to_vec(),1)?;
    assert!(query::DiskSession::open(&f.0,r,0).is_err());
    assert!(query::DiskSession::open(&f.0,r,9).is_err());
    let mut s=query::DiskSession::open(&f.0,r,3)?;
    let out=s.query("MATCH (a)-[]->(b) WHERE ID(b)=1 RETURN ID(a)")?;
    assert!(out.output.plan.contains("backward ID"));
    assert_eq!(out.output.inspected,1);
    assert_eq!(out.output.rows.len(),1);
    drop(s);
    let mut data=fs::read(&f.0)?;
    data[10]^=1;
    fs::write(&f.0,data)?;
    assert!(query::DiskSession::open(&f.0,r,1).is_err());
    Ok(())
}
