//! The first program on a real D71 disk is the one VICE's `c1541` reads.
//!
//! Point `FORMAT198X_D71_CORPUS_DIR` at a directory of them; its subdirectories are searched too.
//! Refused files are listed, not judged.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_commodore_c128_d71::{D71FileType, extract_first_prg, parse_directory};

/// What VICE's `c1541` reads as the first file on the disk.
fn c1541_first_file(image: &Path) -> Option<Vec<u8>> {
    let out = env::temp_dir().join(format!("format198x-d71-corpus-{}", std::process::id()));
    let _ = fs::remove_file(&out);
    Command::new(env::var_os("C1541").unwrap_or_else(|| "c1541".into()))
        .arg("-attach")
        .arg(image)
        .args(["-read", "*"])
        .arg(&out)
        .output()
        .expect("run c1541");
    let bytes = fs::read(&out).ok();
    let _ = fs::remove_file(&out);
    bytes
}

/// Every file under `dir` whose extension is one of `exts`, in any case.
fn files(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).expect("read corpus") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path
                .extension()
                .is_some_and(|ext| exts.iter().any(|e| ext.eq_ignore_ascii_case(e)))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
#[ignore = "FIXTURE: set FORMAT198X_D71_CORPUS_DIR to a directory of real files"]
fn real_files_survive() {
    let Ok(dir) = env::var("FORMAT198X_D71_CORPUS_DIR") else {
        panic!("set FORMAT198X_D71_CORPUS_DIR");
    };
    let (mut checked, mut refused) = (0, 0);
    for path in files(Path::new(&dir), &["d71"]) {
        let bytes = fs::read(&path).expect("read file");
        let directory = match parse_directory(&bytes) {
            Ok(directory) => directory,
            Err(error) => {
                println!("refused: {}: {error}", path.display());
                refused += 1;
                continue;
            }
        };
        // `*` names the first file, so this needs the first file to be a PRG.
        if directory
            .entries
            .first()
            .is_none_or(|entry| entry.file_type != D71FileType::Prg)
        {
            println!("no program first: {}", path.display());
            continue;
        }
        let Some(theirs) = c1541_first_file(&path) else {
            println!("c1541 read nothing: {}", path.display());
            continue;
        };
        let ours = extract_first_prg(&bytes).expect("read the first program");
        assert!(
            ours.data == theirs,
            "{}: {} differs",
            path.display(),
            ours.name
        );
        checked += 1;
    }
    println!("checked={checked} refused={refused}");
    assert!(checked > 0, "no file was read");
}
