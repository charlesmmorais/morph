//! Query a pinned remote MORPH011 object. No credentials are embedded.
use morph_format::horizon::{Between, HttpSource, Reader};

fn main() -> Result<(),Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 8 {
        return Err("expected URL LENGTH QUOTED_ETAG INDEX_HEX OUTPUT_ID FILTER_ID MIN MAX".into());
    }
    let hex = args[3].as_bytes();
    if hex.len()!=64 || !hex.iter().all(u8::is_ascii_hexdigit) {
        return Err("expected a 32-byte index digest in hex".into());
    }
    let mut id = [0;32];
    for (dst,pair) in id.iter_mut().zip(hex.chunks_exact(2)) {
        *dst = u8::from_str_radix(std::str::from_utf8(pair)?,16)?;
    }
    let source = HttpSource::new(&args[0],args[1].parse()?,&args[2])?;
    let mut reader = Reader::open(source,id)?;
    let pred = Between { field:args[5].parse()?,min:args[6].parse()?,max:args[7].parse()? };
    let report = reader.scan(0..reader.rows(),&[args[4].parse()?],Some(pred),|batch| {
        for row in batch.rows { println!("{:?}",row[0]); }
        Ok(())
    })?;
    eprintln!("metadata_bytes={} scan={report:?}",reader.metadata_bytes());
    Ok(())
}
