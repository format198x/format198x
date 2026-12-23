//! Every program in a real T64 file is the bytes its directory entry points at.
//!
//! Point `FORMAT198X_T64_CORPUS_DIR` at a directory of them; its subdirectories are searched too.
//! Refused files are listed, not judged.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use format198x_commodore_c64_t64::extract_programs;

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
#[ignore = "FIXTURE: set FORMAT198X_T64_CORPUS_DIR to a directory of real files"]
fn real_files_survive() {
    let Ok(dir) = env::var("FORMAT198X_T64_CORPUS_DIR") else {
        panic!("set FORMAT198X_T64_CORPUS_DIR");
    };
    let (mut checked, mut refused) = (0, 0);
    for path in files(Path::new(&dir), &["t64"]) {
        let bytes = fs::read(&path).expect("read file");
        match extract_programs(&bytes) {
            Ok(programs) => {
                for program in &programs {
                    // The entry is found again here, without the crate.
                    let found = bytes[64..].as_chunks::<32>().0.iter().any(|entry| {
                        let at = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]);
                        let at = usize::try_from(at).expect("offset");
                        entry[0] == 1
                            && entry[2..4] == program.start_address.to_le_bytes()
                            && bytes.get(at..at + program.data.len()) == Some(&program.data[..])
                    });
                    assert!(found, "{}: {}", path.display(), program.name);
                }
                checked += 1;
            }
            Err(error) => {
                println!("refused: {}: {error}", path.display());
                refused += 1;
            }
        }
    }
    println!("checked={checked} refused={refused}");
    assert!(checked > 0, "no file was read");
}
