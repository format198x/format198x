//! Independent RDB and FFS check with amitools 0.10.2.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
#[ignore = "requires rdbtool and xdftool from amitools 0.10.2"]
fn generated_disk_exports_and_recovers_with_amitools() {
    let rdbtool = std::env::var_os("FORMAT198X_RDBTOOL").expect("set FORMAT198X_RDBTOOL");
    let xdftool = std::env::var_os("FORMAT198X_XDFTOOL").expect("set FORMAT198X_XDFTOOL");
    let dir = Scratch::new();
    let disk = common::volume().build().expect("build qualification HDF");
    std::fs::write(dir.0.join("qualify.hdf"), disk).expect("write qualification HDF");

    let info = run(
        &dir.0,
        Command::new(&rdbtool).args(["-r", "qualify.hdf", "info"]),
    );
    for field in [
        "heads=1 sectors=32 block_size=512",
        "rdb_blks=[0:31,#32]",
        "'DH1'",
        "DOS1/0x444f5301",
        "bootable=0",
        "automount=1",
    ] {
        assert!(info.contains(field), "missing {field:?}:\n{info}");
    }
    eprint!("{info}");
    run(
        &dir.0,
        Command::new(&rdbtool).args(["-r", "qualify.hdf", "export", "DH1", "partition.hdf"]),
    );
    assert_eq!(
        std::fs::metadata(dir.0.join("partition.hdf"))
            .expect("stat exported partition")
            .len(),
        4064 * 512
    );
    let list = run(
        &dir.0,
        Command::new(xdftool).args([
            "-r",
            "partition.hdf",
            "list",
            "+",
            "read",
            common::TEXT_PATH,
            "hello.txt",
            "+",
            "read",
            common::PAYLOAD_PATH,
            "payload.bin",
        ]),
    );
    for name in [
        common::LABEL,
        "DOS1:ffs",
        "nested",
        "hello.txt",
        "payload.bin",
        "empty",
    ] {
        assert!(list.contains(name), "missing {name:?}:\n{list}");
    }
    assert_eq!(
        std::fs::read(dir.0.join("hello.txt")).expect("read extracted text file"),
        common::TEXT
    );
    assert_eq!(
        std::fs::read(dir.0.join("payload.bin")).expect("read extracted binary file"),
        common::payload()
    );
}

fn run(dir: &Path, command: &mut Command) -> String {
    let output = command.current_dir(dir).output().expect("run amitools");
    let text = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{command:?} failed:\n{text}{stderr}"
    );
    text.into_owned()
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("format198x-hdf-amitools-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("create scratch directory");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
