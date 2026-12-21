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
