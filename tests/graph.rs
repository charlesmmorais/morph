use morph_format::{graph::*, identity::{self,LogicalProfile}, memory::History};
use std::{fs,io};

fn vectors() -> Vec<Vec<u8>> {
    include_str!("dimensions.hex").lines().map(|line| {
        (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i+2],16).unwrap()).collect()
    }).collect()
}

fn multi() -> Graph {
    let data = &vectors()[3];
    Graph::from_canonical(&data[13..data.len()-32]).unwrap()
}

#[test]
fn python_vectors_and_layout_identity() -> io::Result<()> {
    let mut physical = std::collections::BTreeSet::new();
    let vectors = vectors();
    assert_eq!(vectors.len(),6);
    for set in vectors.chunks_exact(3) {
        let id = set[0][set[0].len()-32..].try_into().unwrap();
        for (bytes,layout) in set.iter().zip([Layout::EdgeList,Layout::Csr,Layout::Csc]) {
            let r = Reader::open(bytes,id)?;
            assert_eq!(r.layout(),layout);
            assert_eq!(identity::logical_id(r.graph())?,id);
            assert!(physical.insert(identity::physical_id(bytes.as_slice())?));
            assert_eq!(&Reader::build(r.graph().clone(),layout).encode()?,bytes);
            assert!(Reader::open(bytes,[0;32]).is_err());
            for n in 0..bytes.len() { assert!(Reader::open(&bytes[..n],id).is_err()); }
        }
    }
    Ok(())
}

#[test]
fn indexed_and_scanned_neighborhoods() -> io::Result<()> {
    let g = multi();
    for layout in [Layout::EdgeList,Layout::Csr,Layout::Csc] {
        let r = Reader::build(g.clone(),layout);
        let ids = |v,d| r.incident(v,d).unwrap().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(ids(1,Direction::Out),[10,11]);
        assert_eq!(ids(2,Direction::In),[10,11,12]);
        assert_eq!(ids(2,Direction::Out),[12]);
        assert!(ids(3,Direction::In).is_empty());
        assert!(r.incident(0,Direction::Out).is_err());
    }
    Ok(())
}

#[test]
fn permuted_slots_sparse_ids_and_reverse_order() -> io::Result<()> {
    let g = multi();
    let mut vs = g.vertices().to_vec();
    let mut es = g.edges().to_vec();
    vs.reverse();
    es.reverse();
    es[0].attrs.properties.reverse();
    assert_eq!(Graph::new(vs.clone(),es.clone())?,g);
    vs[0].id = u64::MAX;
    es[2].src = u64::MAX;
    es[1].dst = 1;
    let graph = Graph::new(vs,es)?;
    for (layout,slots) in [(Layout::Csr,[1,2,0]),(Layout::Csc,[1,0,2])] {
        let data = Reader::build(graph.clone(),layout).encode()?;
        let r = Reader::open(&data,identity::logical_id(&graph)?)?;
        assert_eq!(r.slots(),slots);
        for v in graph.vertices() {
            for d in [Direction::In,Direction::Out] {
                let expected: Vec<_> = graph.edges().iter().filter(|e|
                    if d==Direction::Out { e.src==v.id } else { e.dst==v.id }).collect();
                assert_eq!(r.incident(v.id,d)?.collect::<Vec<_>>(),expected);
            }
        }
    }
    Ok(())
}

#[test]
fn reject_invalid_model_and_records() -> io::Result<()> {
    let g = multi();
    let vs = g.vertices().to_vec();
    let es = g.edges().to_vec();
    assert!(Graph::new(vs[1..].to_vec(),es.clone()).is_err());
    let mut dup = es.clone();
    dup.push(es[0].clone());
    assert!(Graph::new(vs.clone(),dup).is_err());
    let mut v = vs.clone();
    v[0].attrs.properties.push(("name".into(),Value::Null));
    assert!(Graph::new(v,es.clone()).is_err());
    let mut changed = es.clone();
    changed[2].attrs.properties.pop();
    assert_ne!(identity::logical_id(&Graph::new(vs,changed)?)?,identity::logical_id(&g)?);
    let c = g.canonical_bytes()?;
    for (at,b) in [(0,255),(8,0),(20,255),(40,255),(41,2)] {
        let mut bytes = c.clone();
        bytes[at] = b;
        assert!(Graph::from_canonical(&bytes).is_err());
    }
    let mut data = c;
    data[16..20].fill(255);
    assert!(Graph::from_canonical(&data).is_err());
    Ok(())
}

#[test]
fn reject_wrong_owner_duplicate_slot_and_invalid_offsets() -> io::Result<()> {
    let id = identity::logical_id(&multi())?;
    let original = &vectors()[4];
    let start = original.len()-32-28;
    for (i,value) in [(0,1u32),(1,1),(2,0),(3,4),(4,2),(5,0),(6,u32::MAX)] {
        let mut bytes = original.clone();
        bytes[start+4*i..start+4*i+4].copy_from_slice(&value.to_le_bytes());
        assert!(Reader::open(&bytes,id).is_err());
    }
    let mut extra = original.clone();
    extra.push(0);
    assert!(Reader::open(&extra,id).is_err());
    Ok(())
}

#[test]
fn pinned_references_and_interrupted_publication() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("dimensions-test-{}.morph",std::process::id()));
    let mut s = GraphStore::create(&path)?;
    let r = Reader::build(multi(),Layout::EdgeList);
    let empty = Reader::build(Graph::new(vec![],vec![])?,Layout::Csr);
    assert!(s.commit(None,&[Update::Put(7,&r)]).is_err());
    let a = s.commit(None,&[Update::Put(7,&r),Update::Put(42,&empty)])?;
    let len = s.history().valid_len();
    assert!(s.commit(Some(a),&[Update::Delete(42)]).is_err());
    let csr = Reader::build(multi(),Layout::Csr);
    let b = s.commit(Some(a),&[Update::Put(7,&csr)])?;
    assert_ne!(a,b);
    assert!(s.commit(Some(a),&[Update::Put(7,&r)]).is_err());
    drop(s);
    let bytes = fs::read(&path)?;
    for n in len..bytes.len() {
        let recovered = History::recover(&bytes[..n])?;
        assert_eq!(recovered.head(),Some(a));
        assert_eq!(read_at(&recovered,a,7)?.layout(),Layout::EdgeList);
    }
    let mut reopened = GraphStore::open(&path)?;
    assert_eq!(read_at(reopened.history(),b,7)?.layout(),Layout::Csr);
    let c = reopened.commit(Some(b),&[Update::Delete(42),Update::Put(7,&empty)])?;
    assert!(read_at(reopened.history(),c,42).is_err());
    assert!(read_at(reopened.history(),a,42).is_ok());
    drop(reopened);
    fs::remove_file(path)
}
