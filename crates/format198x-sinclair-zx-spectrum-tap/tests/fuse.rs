//! This crate against libspectrum, through Fuse's `tzxlist` and `tapeconv`,
//! in both directions:
//!
//! - `tzxlist` lists the tapes this crate writes with each block's length
//!   and checksum verdict, a deliberately damaged block and a block with no
//!   parity byte included;
//! - a tape taken through `tapeconv` to TZX and back, which libspectrum
//!   reads and writes, comes back byte for byte and decodes here unchanged.
//!
//! Ignored by default. Set `TZXLIST` and `TAPECONV` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate sinclair-zx-spectrum-tap`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_tap::{Header, HeaderKind, Parity, TapBlock, decode, encode};

fn blocks() -> Vec<TapBlock> {
    // 10 PRINT "HI"
    let program = b"\x00\x0a\x06\x00\xf5\x22HI\x22\x0d".to_vec();
    let length = program.len() as u16;
    vec![
        Header::new(HeaderKind::Program, "hello", length, 10, length).block(),
        TapBlock::data(program),
        Header::new(HeaderKind::Code, "screen", 6912, 16384, 32768).block(),
        TapBlock::data((0..6912u32).map(|i| (i * 31) as u8).collect()),
        Header::new(HeaderKind::NumberArray, "nums", 16, 0x8100, 32768).block(),
        TapBlock::data((0..16u8).collect()),
        TapBlock::new(0x42, (0..=255u8).collect()),
        TapBlock::data(Vec::new()),
        // Damaged on purpose: the parity byte is wrong, and stays wrong.
        TapBlock::data(vec![1, 2, 3]).with_parity(Parity::Stored(0x55)),
        // A flag alone, as some tapes carry for loaders other than the ROM's.
        TapBlock::new(0xE8, Vec::new()).with_parity(Parity::Missing),
    ]
}

fn run(variable: &str, default: &str, args: &[&str]) -> String {
    let tool = std::env::var(variable).unwrap_or_else(|_| default.to_owned());
    let output = Command::new(&tool)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("run {tool}: {e}"));
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{tool} {args:?} failed:\n{text}");
    text
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("format198x-tap-fuse-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Scratch(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(path: &Path) -> &str {
    path.to_str().expect("UTF-8 scratch path")
}

/// Each block's `Block length` and checksum verdict, in `tzxlist`'s order.
fn listed(listing: &str) -> Vec<(usize, Option<bool>)> {
    let mut blocks = Vec::new();
    for section in listing.split("--= Block #").skip(1) {
        let length = section
            .lines()
            .find_map(|line| line.trim().strip_prefix("Block length: "))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("no block length in:\n{section}"));
        let verdict = section
            .lines()
            .find(|line| line.trim().starts_with("Checksum:"))
            .map(|line| line.contains("(PASS)"));
        blocks.push((length, verdict));
    }
    blocks
}

#[test]
#[ignore = "needs Fuse's tzxlist; set TZXLIST or put it on PATH"]
fn tzxlist_lists_the_tapes_this_crate_writes() {
    let scratch = Scratch::new("list");
    let tape = scratch.path("ours.tap");
    let blocks = blocks();
    std::fs::write(&tape, encode(&blocks).expect("fits")).expect("our tape");

    let listing = run("TZXLIST", "tzxlist", &[text(&tape)]);
    let expected: Vec<(usize, Option<bool>)> = blocks
        .iter()
        .map(|block| {
            // tzxlist XORs every byte before a block's last and compares the
            // result with the last. For a flag alone that is nothing against
            // the flag, which passes only a $00 flag.
            let verdict = match block.parity {
                Parity::Missing => block.flag == 0,
                _ => block.parity_ok(),
            };
            (block.tape_bytes().len(), Some(verdict))
        })
        .collect();
    assert_eq!(listed(&listing), expected, "{listing}");
    assert!(
        listing.contains("Program: \"hello     \" LINE 10"),
        "{listing}"
    );
    assert!(listing.contains("\"screen    \""), "{listing}");
}

#[test]
#[ignore = "needs Fuse's tapeconv; set TAPECONV or put it on PATH"]
fn tapes_libspectrum_rewrites_come_back_byte_for_byte() {
    let scratch = Scratch::new("convert");
    let ours = scratch.path("ours.tap");
    let tzx = scratch.path("via.tzx");
    let theirs = scratch.path("theirs.tap");
    let bytes = encode(&blocks()).expect("fits");
    std::fs::write(&ours, &bytes).expect("our tape");

    run("TAPECONV", "tapeconv", &[text(&ours), text(&tzx)]);
    run("TAPECONV", "tapeconv", &[text(&tzx), text(&theirs)]);
    let rewritten = std::fs::read(&theirs).expect("libspectrum's tape");
    assert_eq!(rewritten, bytes, "libspectrum's TAP differs from ours");
    // Decoding fills each block's stored parity; compare with the blocks as
    // built, not with this crate's own decode of its own bytes.
    let expected: Vec<TapBlock> = blocks()
        .into_iter()
        .map(|block| match block.written_parity() {
            Some(byte) => block.with_parity(Parity::Stored(byte)),
            None => block,
        })
        .collect();
    assert_eq!(decode(&rewritten).expect("decode"), expected);
}
