//! The pulses, machine and video standard of a real TAP file survive a write and a read.
//!
//! Point `FORMAT198X_C64_TAP_CORPUS_DIR` at a directory of them; its subdirectories are searched too.
//! Refused files are listed, not judged.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use format198x_commodore_c64_tap::{encode_tap, parse_tap};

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
#[ignore = "FIXTURE: set FORMAT198X_C64_TAP_CORPUS_DIR to a directory of real files"]
fn real_files_survive() {
    let Ok(dir) = env::var("FORMAT198X_C64_TAP_CORPUS_DIR") else {
        panic!("set FORMAT198X_C64_TAP_CORPUS_DIR");
    };
    let (mut checked, mut refused) = (0, 0);
    let mut leading_zero_round_trips = 0;
    for path in files(Path::new(&dir), &["tap"]) {
        let bytes = fs::read(&path).expect("read file");
        match parse_tap(&bytes) {
            Ok(image) => {
                let again = encode_tap(&image).expect("write what was read");
                if image.version == 1 && bytes[20..].starts_with(&[0; 4]) {
                    assert_eq!(image.pulses.first(), Some(&0), "{}", path.display());
                    assert!(again[20..].starts_with(&[0; 4]), "{}", path.display());
                    leading_zero_round_trips += 1;
                }
                assert!(
                    parse_tap(&again).as_ref() == Ok(&image),
                    "{} changed on write",
                    path.display()
                );
                // A short pulse stored in the long form is written in the short one.
                if again != bytes {
                    println!("same pulses, different bytes: {}", path.display());
                }
                checked += 1;
            }
            Err(error) => {
                println!("refused: {}: {error}", path.display());
                refused += 1;
            }
        }
    }
    println!(
        "checked={checked} refused={refused} leading_zero_round_trips={leading_zero_round_trips}"
    );
    assert!(checked > 0, "no file was read");
}
