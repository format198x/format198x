//! Generate the original qualification image and the two expected guest files.

#[path = "../tests/common/mod.rs"]
mod common;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: amiga-hdf-fixture OUTPUT_DIRECTORY")?;
    std::fs::create_dir_all(&out)?;
    std::fs::write(out.join("qualify.hdf"), common::volume().build()?)?;
    std::fs::write(out.join("hello.txt"), common::TEXT)?;
    std::fs::write(out.join("payload.bin"), common::payload())?;
    Ok(())
}
