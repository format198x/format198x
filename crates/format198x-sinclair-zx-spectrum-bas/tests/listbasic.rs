//! This crate's tokeniser against the genuine 48K ROM, through Fuse's
//! `listbasic` (libspectrum): the program this crate stores for the ROM LIST
//! cases (tests/fixtures/rom-list), put on a tape and listed by `listbasic`,
//! must list as the ROM listed those cases.
//!
//! `listbasic` right-aligns line numbers in five columns where the ROM uses
//! four, so leading and trailing spaces are not compared. It does not print
//! the hidden five-byte numbers; tests/rom_numbers.rs checks those.
//!
//! Ignored by default. Set `LISTBASIC` (or put it on `PATH`), or run
//! `scripts/check-reference.py --crate sinclair-zx-spectrum-bas`.

use std::path::PathBuf;
use std::process::Command;

use format198x_sinclair_zx_spectrum_bas::tokenise_listing;

/// A TAP block: length, flag, data and the XOR checksum of flag and data.
fn tap_block(flag: u8, data: &[u8]) -> Vec<u8> {
    let checksum = data.iter().fold(flag, |sum, &b| sum ^ b);
    let length = u16::try_from(data.len() + 2).expect("block fits a TAP");
    let mut block = length.to_le_bytes().to_vec();
    block.push(flag);
    block.extend_from_slice(data);
    block.push(checksum);
    block
}

/// A tape holding `program` as a BASIC program with no auto-start line and
/// no variables.
fn tape(program: &[u8]) -> Vec<u8> {
    let length = u16::try_from(program.len()).expect("program fits a tape");
    let mut header = vec![0];
    header.extend_from_slice(b"cases     ");
    header.extend_from_slice(&length.to_le_bytes());
    header.extend_from_slice(&0x8000u16.to_le_bytes());
    header.extend_from_slice(&length.to_le_bytes());
    [tap_block(0x00, &header), tap_block(0xFF, program)].concat()
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("format198x-bas-listbasic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "needs Fuse's listbasic; set LISTBASIC or put it on PATH"]
fn listbasic_lists_what_the_rom_lists_for_this_crates_programs() {
    let source = include_str!("fixtures/rom-list/cases.bas");
    let rom: Vec<&str> = include_str!("fixtures/rom-list/cases.list")
        .lines()
        .map(str::trim)
        .collect();
    let program = tokenise_listing(source).expect("cases tokenise").bytes;

    let scratch = Scratch::new();
    let file = scratch.0.join("cases.tap");
    std::fs::write(&file, tape(&program)).expect("our tape");
    let tool = std::env::var("LISTBASIC").unwrap_or_else(|_| "listbasic".to_owned());
    let output = Command::new(&tool)
        .arg(&file)
        .output()
        .unwrap_or_else(|e| panic!("run {tool}: {e}"));
    let listing = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{tool} failed:\n{listing}{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let listed: Vec<&str> = listing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(listed.len(), rom.len(), "lines listed:\n{listing}");
    for (got, want) in listed.iter().zip(&rom) {
        assert_eq!(got, want, "the ROM lists `{want}`");
    }
}
