//! This crate against libspectrum, through Fuse's `tzxlist` and `tapeconv`,
//! in both directions:
//!
//! - `tzxlist` lists the tapes this crate writes with the same block types,
//!   in order, and the same data lengths;
//! - the TZX `tapeconv` writes from them decodes here, with the block types
//!   `tzxlist` reports for that file and every data block's bytes intact.
//!
//! libspectrum rewrites some blocks (it writes a pause as a pure tone), so
//! whole files are not compared.
//!
//! Ignored by default. Set `TZXLIST` and `TAPECONV` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate tzx`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_tzx::{Block, Tzx, Version, decode, encode};

fn u24(n: usize) -> [u8; 3] {
    let b = (n as u32).to_le_bytes();
    [b[0], b[1], b[2]]
}

fn tape() -> Tzx {
    let data: Vec<u8> = (0..300u32).map(|i| (i * 7) as u8).collect();
    let mut header = vec![0x00, 0x00];
    header.extend_from_slice(b"hello     ");
    header.extend_from_slice(&[5, 0, 10, 0, 5, 0]);
    header.push(header.iter().fold(0, |p, b| p ^ b));

    let mut turbo = Vec::new();
    for word in [2168u16, 667, 735, 855, 1710, 3223] {
        turbo.extend_from_slice(&word.to_le_bytes());
    }
    turbo.push(8);
    turbo.extend_from_slice(&500u16.to_le_bytes());
    turbo.extend_from_slice(&u24(data.len()));
    turbo.extend_from_slice(&data);

    let mut pure = Vec::new();
    for word in [855u16, 1710] {
        pure.extend_from_slice(&word.to_le_bytes());
    }
    pure.push(6);
    pure.extend_from_slice(&200u16.to_le_bytes());
    pure.extend_from_slice(&u24(data.len()));
    pure.extend_from_slice(&data);

    let mut pulses = vec![3];
    for word in [667u16, 735, 900] {
        pulses.extend_from_slice(&word.to_le_bytes());
    }

    let mut archive = 14u16.to_le_bytes().to_vec();
    archive.extend_from_slice(&[2, 0, 5]);
    archive.extend_from_slice(b"title");
    archive.extend_from_slice(&[3, 4]);
    archive.extend_from_slice(b"1985");

    let block = |id: u8, payload: Vec<u8>| Block::new(id, payload).expect("valid block");
    Tzx::new(
        Version::new(1, 20),
        vec![
            Block::standard_speed(1000, &header).expect("standard block"),
            block(0x11, turbo),
            block(0x12, [2168u16.to_le_bytes(), 100u16.to_le_bytes()].concat()),
            block(0x13, pulses),
            block(0x14, pure),
            block(0x20, 1500u16.to_le_bytes().to_vec()),
            block(0x21, [&[5u8][..], b"group"].concat()),
            block(0x22, Vec::new()),
            block(0x30, [&[4u8][..], b"text"].concat()),
            block(0x32, archive),
        ],
    )
}

/// The bytes a data-carrying block puts on tape, or `None` for any other.
fn data(block: &Block) -> Option<&[u8]> {
    let skip = match block.id() {
        0x10 => 4,
        0x11 => 0x12,
        0x14 => 0x0a,
        _ => return None,
    };
    Some(&block.payload()[skip..])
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
            std::env::temp_dir().join(format!("format198x-tzx-fuse-{}-{test}", std::process::id()));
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

/// Each block's type and, for a data block, its `Block length`, in
/// `tzxlist`'s order.
fn listed(listing: &str) -> Vec<(u8, Option<usize>)> {
    listing
        .split("--= Block #")
        .skip(1)
        .map(|section| {
            let id = section
                .lines()
                .find_map(|line| line.trim().strip_prefix("Block type 0x"))
                .and_then(|rest| u8::from_str_radix(&rest[..2], 16).ok())
                .unwrap_or_else(|| panic!("no block type in:\n{section}"));
            let length = section
                .lines()
                .find_map(|line| {
                    // Standard blocks say "Block length"; turbo and pure
                    // data blocks say "Data length".
                    let line = line.trim();
                    line.strip_prefix("Block length: ")
                        .or_else(|| line.strip_prefix("Data length: "))
                })
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|n| n.parse().ok());
            (id, length)
        })
        .collect()
}

#[test]
#[ignore = "needs Fuse's tzxlist; set TZXLIST or put it on PATH"]
fn tzxlist_lists_the_tapes_this_crate_writes() {
    let scratch = Scratch::new("list");
    let file = scratch.path("ours.tzx");
    let tape = tape();
    std::fs::write(&file, encode(&tape)).expect("our tape");

    let listing = run("TZXLIST", "tzxlist", &[text(&file)]);
    let expected: Vec<(u8, Option<usize>)> = tape
        .blocks
        .iter()
        .map(|block| (block.id(), data(block).map(<[u8]>::len)))
        .collect();
    assert_eq!(listed(&listing), expected, "{listing}");
    for detail in [
        "Program: \"hello     \" LINE 10",
        "3223 pilot pulses of 2168 tstates",
        "Sync pulses of 667 and 735 tstates",
        "Data bits are 855 (reset) and 1710 (set) tstates",
        "(8 bits in last byte used)",
        "(6 bits in last byte used)",
    ] {
        assert!(
            listing.contains(detail),
            "{detail:?} missing from:\n{listing}"
        );
    }
}

#[test]
#[ignore = "needs Fuse's tapeconv and tzxlist; set TAPECONV and TZXLIST or put them on PATH"]
fn tapes_libspectrum_writes_decode_here() {
    let scratch = Scratch::new("convert");
    let ours = scratch.path("ours.tzx");
    let theirs = scratch.path("theirs.tzx");
    let tape = tape();
    std::fs::write(&ours, encode(&tape)).expect("our tape");
    run("TAPECONV", "tapeconv", &[text(&ours), text(&theirs)]);

    let rewritten = decode(&std::fs::read(&theirs).expect("libspectrum's tape")).expect("decode");
    let their_listing = run("TZXLIST", "tzxlist", &[text(&theirs)]);
    let ids: Vec<u8> = rewritten.blocks.iter().map(Block::id).collect();
    let listed_ids: Vec<u8> = listed(&their_listing)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(ids, listed_ids, "{their_listing}");

    let ours_data: Vec<&[u8]> = tape.blocks.iter().filter_map(data).collect();
    let their_data: Vec<&[u8]> = rewritten.blocks.iter().filter_map(data).collect();
    assert_eq!(their_data, ours_data);
}
