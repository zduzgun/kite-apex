//! Run after cargo fetch --locked. Creates a separate private build input.
//! No changes to the global cargo cache. No runtime input is generated.
use std::{fs,env,path::Path,io};
const NAME:&str="chematic-ff-1.3.12";
fn copy_dir(src:&Path,dst:&Path)->io::Result<()>{
    fs::create_dir(dst)?;
    for entry in fs::read_dir(src)?{
        let e=entry?;
        let t=e.file_type()?;
        if e.file_name()==".cargo-ok"||e.file_name()==".cargo-checksum.json"{continue}
        if t.is_dir(){copy_dir(&e.path(),&dst.join(e.file_name()))?;}
        else if t.is_file(){fs::copy(e.path(),dst.join(e.file_name()))?;}
        else{return Err(io::Error::other("unexpected link in crate source"))}
    }
    Ok(())
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let args=env::args_os().collect::<Vec<_>>();
    if args.len()!=3{return Err("usage: prepare_mmff SOURCE_CRATE NEW_DIRECTORY".into())}
    let src=Path::new(&args[1]);let dst=Path::new(&args[2]);
    if src.file_name().and_then(|n|n.to_str())!=Some(NAME)||fs::symlink_metadata(src)?.file_type().is_symlink(){return Err("wrong source".into())}
    let name="src/mmff94_numeric/elements.rs";
    let key="10 | 40 | 43 => 28,";
    let new="// KITE: imino hydrogen on MMFF type 48 (S=NH).\n            10 | 40 | 43 | 48 => 28,";
    let text=fs::read_to_string(src.join(name))?;
    if text.matches(key).count()!=1{return Err("unexpected H type mapping".into())}
    if dst.starts_with(src) || dst.exists(){return Err("destination must be new and outside source".into())}
    copy_dir(src,dst)?;
    fs::write(dst.join(name),text.replace(key,new))?;
    println!("Prepared private chematic-ff override in {}",dst.display());
    Ok(())
}