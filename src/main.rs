use morph_format::{Dataset,Layout,read,write};
use std::{fs::{File,OpenOptions},io::{self,BufReader,BufWriter,Write}};
fn save(path:&str,d:&Dataset,l:Layout)->io::Result<()> {
    let mut out=BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);
    write(&mut out,d,l)?; out.flush()?; out.get_ref().sync_all()
}
fn main()->Result<(),Box<dyn std::error::Error>> {
    let a:Vec<String>=std::env::args().collect();
    match a.as_slice() {
        [_,cmd,path] if cmd=="create"=>save(path,&Dataset{rows:2,cols:3,cells:vec![1,2,3,4,5,6]},Layout::Row)?,
        [_,cmd,path] if cmd=="inspect"=>{let(d,l)=read(BufReader::new(File::open(path)?))?;println!("{} rows, {} columns, {:?} layout",d.rows,d.cols,l);},
        [_,cmd,src,dst] if cmd=="transpose"=>{let(d,l)=read(BufReader::new(File::open(src)?))?;save(dst,&d,if l==Layout::Row{Layout::Column}else{Layout::Row})?;},
        _=>return Err("usage: morph-format create FILE | inspect FILE | transpose INPUT OUTPUT".into())
    }
    Ok(())
}
