//! Real tapes: every `.tap` file in a directory, read by this crate and by
//! libspectrum, through Fuse's `tzxlist`.
//!
//! The 48K ROM's tape loader, `LD-BYTES`, decides what a block means: a flag
//! byte, the payload, and a parity byte that makes the XOR of the whole block
//! zero. A TAP file stores those bytes behind a two-byte length. For every
//! file the two readers must agree on the block count, each block's length,
//! the parity verdict and, for each 19-byte block with a `$00` flag (a
//! header to the ROM), all seventeen header bytes. The file must also write
//! back byte for byte.
//!
//! Differences the two readers are known to have, each described by its
//! mechanism rather than by file:
//!
//! - **A zero-length entry.** libspectrum keeps it as an empty block; this
//!   crate skips it, since it holds no flag for a loader to read. Such a file
//!   writes back without the entry.
//! - **A one-byte block** (a flag and nothing else). Both readers keep it
//!   as one byte, but their parity verdicts differ. `tzxlist` XORs no bytes
//!   and compares the result with the flag, so it passes only a `$00` flag.
//!   This crate's `parity_ok()` fails every such block, since the ROM waits
//!   for a parity byte that never comes.
//! - **libspectrum takes the file for another format.** It identifies a file
//!   by scoring its name and content. A `.tap` whose bytes 8 to 11 are all
//!   `$FF`, and that does not start `13 00 00`, scores higher as Warajevo's
//!   unrelated TAP format. A real TAP file that happens to match fails to
//!   read as Warajevo; a real Warajevo file reads as one, and this crate
//!   rightly refuses it. A file that starts `ZXTape!` is a TZX under a `.tap` name: libspectrum
//!   reads it as TZX, and this crate rightly refuses it. Neither file gets a
//!   witness here.
//!
//! Anything else fails the test, listing each file's SHA-256 and name.
//! The test also reports what the ROM would make of the corpus: damaged
//! blocks, flags other than `$00` and `$FF`, and header type bytes outside
//! 0 to 3.
//!
//! Ignored by default: the corpus is real media, never committed. Set
//! `FORMAT198X_SPECTRUM_TAP_CORPUS` to a directory of `.tap` files and
//! `TZXLIST` to Fuse's `tzxlist` (or put it on `PATH`), or run
//! `scripts/check-corpus.py --check spectrum-tap`.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use format198x_sinclair_zx_spectrum_tap::{HEADER_FLAG, Parity, TapBlock, decode, encode};

const CORPUS_ENV: &str = "FORMAT198X_SPECTRUM_TAP_CORPUS";

/// One block as `tzxlist` reports it.
#[derive(Debug, PartialEq, Eq)]
struct Listed {
    length: usize,
    parity_ok: bool,
    header: Option<Vec<u8>>,
}

/// The blocks `tzxlist` lists, in order.
fn listed_blocks(listing: &str) -> Vec<Listed> {
    listing
        .split("--= Block #")
        .skip(1)
        .map(|section| {
            let value = |label: &str| {
                section
                    .lines()
                    .find_map(|line| line.trim().strip_prefix(label))
                    .map(str::trim)
            };
            let length = value("Block length:")
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("no block length in:\n{section}"));
            let parity_ok = value("Checksum:").is_some_and(|rest| rest.ends_with("(PASS)"));
            let header = value("Raw header:").map(|raw| {
                raw.split_whitespace()
                    .filter(|token| *token != "|")
                    .map(|byte| u8::from_str_radix(byte, 16).expect("hex byte"))
                    .collect()
            });
            Listed {
                length,
                parity_ok,
                header,
            }
        })
        .collect()
}

/// What `tzxlist` should report for one of this crate's blocks.
fn expected(block: &TapBlock) -> Listed {
    let length = block.tape_bytes().len();
    let parity_ok = match block.parity {
        // A one-byte block: tzxlist compares an empty XOR with the flag.
        Parity::Missing => block.flag == 0,
        _ => block.parity_ok(),
    };
    let header = (length == 19 && block.flag == HEADER_FLAG).then(|| block.data.clone());
    Listed {
        length,
        parity_ok,
        header,
    }
}

/// The file with its zero-length entries removed, walked independently of
/// this crate's decoder. `None` when the walk runs off the end.
fn without_empty_entries(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut pos = 0;
    while pos < bytes.len() {
        let len = usize::from(u16::from_le_bytes([*bytes.get(pos)?, *bytes.get(pos + 1)?]));
        let entry = bytes.get(pos..pos + 2 + len)?;
        if len > 0 {
            out.extend_from_slice(entry);
        }
        pos += 2 + len;
    }
    Some(out)
}

fn sha256(path: &Path) -> String {
    let output = Command::new("sha256sum")
        .arg(path)
        .output()
        .or_else(|_| {
            Command::new("shasum")
                .args(["-a", "256"])
                .arg(path)
                .output()
        })
        .expect("sha256sum or shasum");
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[test]
#[ignore = "needs a TAP corpus and Fuse's tzxlist; set FORMAT198X_SPECTRUM_TAP_CORPUS"]
fn real_tapes_read_as_libspectrum_reads_them() {
    let Some(corpus) = std::env::var_os(CORPUS_ENV) else {
        assert!(
            std::env::var_os("FORMAT198X_REQUIRE_FIXTURES").is_none(),
            "{CORPUS_ENV} is not set, but fixtures are required"
        );
        eprintln!("skipping: {CORPUS_ENV} not set");
        return;
    };
    let tzxlist = std::env::var("TZXLIST").unwrap_or_else(|_| "tzxlist".to_owned());

    let mut files: Vec<_> = std::fs::read_dir(&corpus)
        .expect("corpus directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("tap"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .tap files in {}", corpus.display());

    let mut outcomes: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rom: BTreeMap<&str, usize> = BTreeMap::new();
    let mut unexplained = Vec::new();

    for path in &files {
        let bytes = std::fs::read(path).expect("corpus file");
        let ours = decode(&bytes);
        let output = Command::new(&tzxlist)
            .arg(path)
            .output()
            .unwrap_or_else(|e| panic!("run {tzxlist}: {e}"));
        let listing = String::from_utf8_lossy(&output.stdout);
        let theirs_ok = output.status.success();

        let stderr = String::from_utf8_lossy(&output.stderr);
        // libspectrum's identification (see the module documentation).
        let warajevo =
            bytes.get(8..12) == Some(&[0xFF; 4][..]) && !bytes.starts_with(&[0x13, 0x00, 0x00]);
        let tzx = bytes.starts_with(b"ZXTape!\x1a");

        let outcome = match (&ours, theirs_ok) {
            (Ok(_), false) if warajevo && stderr.contains("libspectrum_warajevo_read") => {
                Ok("libspectrum takes it for Warajevo's format")
            }
            (Err(_), true) if warajevo => {
                Ok("Warajevo's format named .tap: libspectrum reads it as that")
            }
            (Err(_), true) if tzx => Ok("a TZX named .tap: libspectrum reads it as TZX"),
            (Err(_), false) => Ok("both refuse"),
            (Err(error), true) => Err(format!("only libspectrum reads it; we say {error}")),
            (Ok(_), false) => Err(format!(
                "only this crate reads it; tzxlist says {}",
                stderr.trim()
            )),
            (Ok(blocks), true) => {
                let mut listed = listed_blocks(&listing);
                let empty = listed.iter().filter(|block| block.length == 0).count();
                listed.retain(|block| block.length != 0);
                let wanted: Vec<Listed> = blocks.iter().map(expected).collect();
                let written = encode(blocks).expect("a decoded tape fits");
                if listed != wanted {
                    let at = listed
                        .iter()
                        .zip(&wanted)
                        .position(|(a, b)| a != b)
                        .unwrap_or(listed.len().min(wanted.len()));
                    Err(format!(
                        "block {at}: tzxlist {:?}, we {:?} ({} and {} blocks)",
                        listed.get(at),
                        wanted.get(at),
                        listed.len(),
                        wanted.len()
                    ))
                } else if empty > 0 {
                    if Some(written) == without_empty_entries(&bytes) {
                        Ok("agree, zero-length entries skipped")
                    } else {
                        Err("does not write back, less its zero-length entries".to_owned())
                    }
                } else if written != bytes {
                    Err("does not write back byte for byte".to_owned())
                } else if blocks.iter().any(|block| block.parity == Parity::Missing) {
                    Ok("agree, with a one-byte block")
                } else {
                    Ok("agree")
                }
            }
        };
        match outcome {
            Ok(label) => *outcomes.entry(label).or_default() += 1,
            Err(reason) => {
                *outcomes.entry("unexplained").or_default() += 1;
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                unexplained.push(format!("{} {name}: {reason}", sha256(path)));
            }
        }

        if let Ok(blocks) = &ours {
            for block in blocks {
                *rom.entry("blocks").or_default() += 1;
                if block.parity == Parity::Missing {
                    *rom.entry("blocks with no parity byte, which the ROM cannot load")
                        .or_default() += 1;
                } else if !block.parity_ok() {
                    *rom.entry("blocks the ROM would reject for parity")
                        .or_default() += 1;
                }
                if block.flag != 0x00 && block.flag != 0xFF {
                    *rom.entry("blocks with a flag other than $00 or $FF")
                        .or_default() += 1;
                }
                if block.flag == HEADER_FLAG && block.data.len() == 17 && block.data[0] > 3 {
                    *rom.entry("headers with a type byte above 3").or_default() += 1;
                }
            }
        }
    }

    eprintln!("files: {}", files.len());
    for (label, count) in &outcomes {
        eprintln!("{label}: {count}");
    }
    for (label, count) in &rom {
        eprintln!("ROM view, {label}: {count}");
    }
    for line in &unexplained {
        eprintln!("unexplained: {line}");
    }
    assert!(
        unexplained.is_empty(),
        "{} files disagree for no stated reason",
        unexplained.len()
    );
}
