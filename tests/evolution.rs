use morph_format::{evolution::*, identity::{self,Id}, structure::{self,Field,Kind,Table,Value::*}};
use std::io::{self,Cursor};

fn fixture(layout: Layout) -> (Vec<u8>,Id) {
    let t = Table {
        fields: [Kind::I64,Kind::F64,Kind::Bool,Kind::Utf8,Kind::Bytes].into_iter()
            .enumerate().map(|(i,kind)| Field { id: (10+i) as u32, name: format!("a{i}"),
                kind, nullable:true }).collect(),
        rows: (0..100).map(|i| vec![I64(i),F64(0x7ff8000000000001),
            Bool(i%2==0), if i%2==0 {Null} else {Utf8("ação".into())},Bytes(vec![3;128])]).collect(),
    };
    let mut out = Vec::new();
    structure::write(&mut out,&t,&layout).unwrap();
    (out,identity::logical_id(&t).unwrap())
}

#[test]
fn coaccess_roundtrip_and_idempotence() -> io::Result<()> {
    let (b,id) = fixture(vec![vec![4,0,3,2,1]]);
    let mut trace = Trace::default();
    trace.project(&b,&[11,10])?;
    trace.record(&[10,11],99)?;
    trace.record(&[12,13],50)?;
    let o = evolve(&b,id,&trace,Policy::default(),0,None)?;
    assert_eq!(o.decision,Decision::Rewrite);
    assert_eq!(o.estimates[o.selected].layout,vec![vec![0,1],vec![2,3],vec![4]]);
    assert_ne!(o.source_id,o.output_id);
    let after = o.replacement.unwrap();
    assert!(identity::verify_table(Cursor::new(&after),id,o.output_id)?);
    assert_eq!(structure::project(Cursor::new(&b),&[])?,structure::project(Cursor::new(&after),&[])?);
    let again = evolve(&after,id,&trace,Policy::default(),3,Some(0))?;
    assert_eq!(again.decision,Decision::NoGain);
    assert!(again.replacement.is_none());
    Ok(())
}

#[test]
fn cooldown_then_return_to_rows() -> io::Result<()> {
    let (b,id) = fixture((0..5).map(|i|vec![i]).collect());
    let mut t = Trace::default();
    t.record(&[],100)?;
    let p = Policy {group_access:10000,..Policy::default()};
    let wait = evolve(&b,id,&t,p,7,Some(6))?;
    assert_eq!(wait.decision,Decision::Cooldown);
    assert_eq!(wait.source_id,wait.output_id);
    assert!(wait.replacement.is_none());
    assert_eq!(evolve(&b,id,&t,p,8,Some(6))?.selected,1);
    assert!(evolve(&b,id,&t,p,5,Some(6)).is_err());
    Ok(())
}

#[test]
fn uncertainty_and_exact_tie_keep_source() -> io::Result<()> {
    let (b,id) = fixture(vec![(0..5).collect()]);
    let mut t = Trace::default();
    t.record(&[10],200)?;
    let p = Policy {margin_bps:10000,..Policy::default()};
    assert_eq!(evolve(&b,id,&t,p,0,None)?.decision,Decision::Margin);
    let free = Policy {read_byte:0,storage_byte:0,group_access:0,decode_cell:0,
        peak_byte:0,rewrite_byte:0,..p};
    assert_eq!(evolve(&b,id,&t,free,0,None)?.decision,Decision::NoGain);
    Ok(())
}

#[test]
fn reject_bad_inputs_before_publishing() -> io::Result<()> {
    let (b,id) = fixture(vec![(0..5).collect()]);
    let mut t = Trace::default();
    let p = Policy::default();
    assert!(t.project(&b,&[99]).is_err());
    assert!(t.record(&[10,10],1).is_err());
    assert!(t.record(&[10],0).is_err());
    assert!(evolve(&b,id,&t,p,0,None).is_err());
    t.record(&[10],u32::MAX)?;
    assert!(t.record(&[10],1).is_err());
    assert!(evolve(&b,[0;32],&t,p,0,None).is_err());
    assert!(evolve(&b[0..b.len()-1],id,&t,p,0,None).is_err());
    assert!(evolve(&b,id,&t,Policy{windows:0,..p},0,None).is_err());
    assert!(evolve(&b,id,&t,Policy{margin_bps:10001,..p},0,None).is_err());
    t.record(&[99],1)?;
    assert!(evolve(&b,id,&t,p,0,None).is_err());
    Ok(())
}

#[test]
fn trace_bound_and_max_weights() -> io::Result<()> {
    let mut t = Trace::default();
    for i in 1..=1024 { t.record(&[i],1)?; }
    assert!(t.record(&[1025],1).is_err());
    t.record(&[1],1)?;
    let (b,id) = fixture(vec![(0..5).collect()]);
    let mut t = Trace::default();
    t.record(&[10],u32::MAX)?;
    let p = Policy {windows:u16::MAX, read_byte:u32::MAX, decode_cell:u32::MAX,
        group_access:u32::MAX, peak_byte:u32::MAX, storage_byte:u32::MAX,
        rewrite_byte:u32::MAX,..Policy::default()};
    assert!(evolve(&b,id,&t,p,0,None)?.estimates[0].total > u64::MAX as u128);
    Ok(())
}
