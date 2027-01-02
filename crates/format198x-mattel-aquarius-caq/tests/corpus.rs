//! Real tapes survive a read and a write.
//!
//! Point `FORMAT198X_CAQ_CORPUS_DIR` at a directory of `.caq` files.

use std::{env, fs};

use format198x_mattel_aquarius_caq::{read_caq, write_caq};

#[test]
#[ignore = "FIXTURE: set FORMAT198X_CAQ_CORPUS_DIR to a directory of real files"]
fn real_files_survive() {
    let dir = env::var("FORMAT198X_CAQ_CORPUS_DIR").expect("FORMAT198X_CAQ_CORPUS_DIR");
    let mut checked = 0;
    for entry in fs::read_dir(dir).expect("read corpus") {
        let path = entry.expect("entry").path();
        if !path.extension().is_some_and(|ext| ext == "caq") {
            continue;
        }
        let bytes = fs::read(&path).expect("read file");
        let tape = read_caq(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let again = write_caq(&tape).expect("write what was read");
        assert_eq!(read_caq(&again).as_ref(), Ok(&tape), "{}", path.display());
        let same = if again == bytes { "same" } else { "other" };
        println!(
            "{same} bytes, {} recordings: {}",
            tape.len(),
            path.display()
        );
        checked += 1;
    }
    assert!(checked > 0, "no .caq files");
}
