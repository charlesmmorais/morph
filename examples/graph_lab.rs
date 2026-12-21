//! EXP-008. Deterministic graph, separately timed index construction and traversal.
use morph_format::{graph::*, identity};
use std::{io, time::Instant, hint::black_box};

fn attrs(s: &str) -> Attributes { Attributes { label:s.into(), properties:vec![] } }

fn main() -> io::Result<()> {
    let vertices = (1..=512).map(|id| Vertex {id, attrs:attrs("v")}).collect();
    let edges = (0..4096).map(|i| Edge {
        id:i+1, src:i%512+1, dst:(i*17+i/512)%512+1, attrs:attrs("e"),
    }).collect();
    let g = Graph::new(vertices,edges)?;
    let id = identity::logical_id(&g)?;
    let path = std::env::temp_dir().join(format!("morph-graph-{}.morph",std::process::id()));
    let mut store = GraphStore::create(&path)?;
    let mut head = None;
    println!("layout,bytes,history_bytes,build_ns,open_ns,out_ns,in_ns,out_count,in_count");
    for layout in [Layout::EdgeList, Layout::Csr, Layout::Csc] {
        let graph = g.clone();
        let start = Instant::now();
        let r = Reader::build(graph,layout);
        let build = start.elapsed().as_nanos();
        let data = r.encode()?;
        let start = Instant::now();
        let loaded = Reader::open(&data,id)?;
        let open = start.elapsed().as_nanos();
        assert_eq!(loaded.graph(),&g);
        head = Some(store.commit(head,&[Update::Put(7,&loaded)])?);
        let len = store.history().valid_len();
        let measure = |d| -> io::Result<_> {
            let start = Instant::now();
            let mut count = 0;
            let mut checksum = 0;
            for v in 1..=512 {
                for e in loaded.incident(v,d)? {
                    checksum += black_box(e.id);
                    count += 1;
                }
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(count,4096);
            assert_eq!(checksum,4096*4097/2);
            Ok((ns,count))
        };
        let (out_ns,out_count) = measure(Direction::Out)?;
        let (in_ns,in_count) = measure(Direction::In)?;
        println!("{layout:?},{},{len},{build},{open},{out_ns},{in_ns},{out_count},{in_count}",data.len());
    }
    drop(store);
    std::fs::remove_file(path)
}
