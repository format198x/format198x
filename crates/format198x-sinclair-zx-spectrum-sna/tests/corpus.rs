// SPDX-License-Identifier: GPL-2.0-or-later
//
// The expected listing restates the report code of a tool from fuse-utils, so this
// file keeps that licence and the published package leaves it out.

//! Real snapshots: every `.sna` file in a directory, read by this crate and
//! by libspectrum, through Fuse's `snapdump`.
//!
//! The format's documented layout decides what a file holds: a 27-byte
//! register block, 48K of RAM with the PC pushed on the stack, and for a
//! 128K snapshot the PC, the `$7FFD` byte, a TR-DOS flag and the other RAM
//! banks. For every file this crate reads, the test builds the listing
//! `snapdump` should print from what this crate decoded: every register,
//! the interrupt state, the border, the paging port and every RAM bank's
//! SHA-1. It must match `snapdump`'s, line for line, apart from the file
//! name. The snapshot must also survive being written and read back.
//!
//! The expected listing follows libspectrum's own reading where the format
//! leaves it a choice:
//!
//! - a 48K snapshot's PC is the word at `SP`, and `SP` is listed with that
//!   word popped;
//! - a 128K snapshot loads as a Pentagon 128K, the machine the 128K
//!   extension came from;
//! - IFF1 is IFF2, the one flag the format stores.
//!
//! No difference between the two readers is accepted: on every file they
//! either both read it and agree, or both refuse it. A damaged file
//! (one too short, too long for its paged bank, or with two different
//! copies of a duplicated bank) this crate must refuse as libspectrum does.
//!
//! Anything else fails the test, listing each file's SHA-256 and name.
//!
//! Ignored by default: the corpus is real media, never committed. Set
//! `FORMAT198X_SPECTRUM_SNA_CORPUS` to a directory of `.sna` files and
//! `SNAPDUMP` to Fuse's `snapdump` (or put it on `PATH`), or run
//! `scripts/check-corpus.py --check spectrum-sna`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use format198x_sinclair_zx_spectrum_sna::{BANK_LEN, Sna, SnaError};

const CORPUS_ENV: &str = "FORMAT198X_SPECTRUM_SNA_CORPUS";

// What libspectrum holds for a value a file does not set.
const LIB_TSTATES: u32 = 69_664;
const LIB_PORT_7FFD: u8 = 0x07;
const LIB_PORT_1FFD: u8 = 0x08;
const LIB_AY_REGISTER: u8 = 0x0E;

/// The lines `snapdump` should print for a file this crate reads.
fn expected(sna: &Sna) -> Vec<String> {
    let r = sna.registers;
    let mut lines = Vec::new();
    let mut line = |text: String| lines.push(text);
    let pentagon = sna.extension.is_some();
    line(format!(
        "machine: {}",
        if pentagon {
            "Pentagon 128K"
        } else {
            "Spectrum 48K"
        }
    ));
    line(String::new());
    line("REGISTERS".to_owned());
    // A 48K snapshot's PC is popped from the stack.
    let pc = sna.pc().unwrap_or(0);
    let sp = if pentagon { r.sp } else { r.sp.wrapping_add(2) };
    for (name, value) in [
        ("PC:  ", pc),
        ("SP:  ", sp),
        ("AF:  ", r.af),
        ("AF': ", r.af_alt),
        ("BC:  ", r.bc),
        ("BC': ", r.bc_alt),
        ("DE:  ", r.de),
        ("DE': ", r.de_alt),
        ("HL:  ", r.hl),
        ("HL': ", r.hl_alt),
        ("IX:  ", r.ix),
        ("IY:  ", r.iy),
    ] {
        line(format!("{name}0x{value:04X}"));
    }
    line(format!("I:   0x{:02X}", r.i));
    line(format!("R:   0x{:02X}", r.r));
    line("meptr:  0x0000".to_owned());
    line(format!("IFF1:   {}", u8::from(r.iff2)));
    line(format!("IFF2:   {}", u8::from(r.iff2)));
    line(format!("IM:     {}", r.im & 0x03));
    line("halted: 0".to_owned());
    line("last instruction EI: 0".to_owned());
    line("last instruction set flags: 0".to_owned());
    line(String::new());
    line("RAM PAGES".to_owned());
    if pentagon {
        for bank in 0..8 {
            let data = sna.bank(bank).expect("every bank of a 128K snapshot");
            line(format!(
                "ram_page_{bank} size: 0x4000, sha1: {}",
                sha1(data)
            ));
        }
    } else {
        // $4000 is RAM page 5, $8000 page 2 and $C000 page 0.
        for (page, at) in [(0, 2), (2, 1), (5, 0)] {
            let data = &sna.ram[at * BANK_LEN..(at + 1) * BANK_LEN];
            line(format!(
                "ram_page_{page} size: 0x4000, sha1: {}",
                sha1(data)
            ));
        }
    }
    line(String::new());
    line("PERIPHERAL STATUS".to_owned());
    line(format!("tstates: {LIB_TSTATES}"));
    line("late timings: 0".to_owned());
    line(format!("ULA: {:02X}", sna.border & 0x07));
    let port_7ffd = sna
        .extension
        .as_ref()
        .map_or(LIB_PORT_7FFD, |ext| ext.port_7ffd);
    line(format!("128 mem: 0x{port_7ffd:02X}"));
    line(format!("+3 mem: 0x{LIB_PORT_1FFD:02X}"));
    if pentagon {
        line(format!("AY: 0x{LIB_AY_REGISTER:02X}"));
        let mut text = "AY registers:".to_owned();
        for _ in 0..16 {
            let _ = write!(text, " 00");
        }
        line(text);
    }
    line("Joysticks: 0".to_owned());
    line("Peripherals: ".to_owned());
    line(String::new());
    lines
}

/// Whether `snapdump`'s listing, less its file name line, is the expected
/// one.
fn compare(expected: &[String], listing: &str) -> Result<(), String> {
    let theirs: Vec<&str> = listing
        .lines()
        .filter(|line| !line.starts_with("filename: "))
        .collect();
    for (at, (want, got)) in expected.iter().zip(&theirs).enumerate() {
        if want != got {
            return Err(format!("line {at}: snapdump {got:?}, we {want:?}"));
        }
    }
    if expected.len() == theirs.len() {
        Ok(())
    } else {
        Err(format!(
            "snapdump printed {} lines, we expected {}",
            theirs.len(),
            expected.len()
        ))
    }
}

/// Whether the snapshot writes and reads back unchanged.
fn round_trips(sna: &Sna) -> Result<(), String> {
    let bytes = sna.encode().map_err(|e| format!("does not encode: {e}"))?;
    let back = Sna::parse(&bytes).map_err(|e| format!("does not reread: {e}"))?;
    if back == *sna {
        Ok(())
    } else {
        Err("rereads differently".to_owned())
    }
}

/// An error's kind: its variant, without the numbers that make each one
/// unique.
fn kind(error: &SnaError) -> String {
    let debug = format!("{error:?}");
    debug
        .split([' ', '(', '{'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn sha1(data: &[u8]) -> String {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (state, add) in h.iter_mut().zip([a, b, c, d, e]) {
            *state = state.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

fn file_sha256(path: &Path) -> String {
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
#[ignore = "needs an SNA corpus and Fuse's snapdump; set FORMAT198X_SPECTRUM_SNA_CORPUS"]
fn real_snapshots_read_as_libspectrum_reads_them() {
    let Some(corpus) = std::env::var_os(CORPUS_ENV) else {
        assert!(
            std::env::var_os("FORMAT198X_REQUIRE_FIXTURES").is_none(),
            "{CORPUS_ENV} is not set, but fixtures are required"
        );
        eprintln!("skipping: {CORPUS_ENV} not set");
        return;
    };
    let snapdump = std::env::var("SNAPDUMP").unwrap_or_else(|_| "snapdump".to_owned());

    let mut files: Vec<_> = std::fs::read_dir(&corpus)
        .expect("corpus directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sna"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .sna files in {}", corpus.display());

    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let mut unexplained = Vec::new();

    for path in &files {
        let raw = std::fs::read(path).expect("corpus file");
        let ours = Sna::parse(&raw);
        let output = Command::new(&snapdump)
            .arg(path)
            .output()
            .unwrap_or_else(|e| panic!("run {snapdump}: {e}"));
        let listing = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let theirs_ok = output.status.success();

        let outcome = match &ours {
            Err(error) if theirs_ok => Err(format!("only libspectrum reads it; we say {error}")),
            Err(error) => Ok(format!("both refuse; we say {}", kind(error))),
            Ok(_) if !theirs_ok => Err(format!(
                "only this crate reads it ({} bytes); snapdump says {}",
                raw.len(),
                stderr.trim()
            )),
            Ok(sna) => compare(&expected(sna), &listing)
                .map(|()| "agree".to_owned())
                .and_then(|label| round_trips(sna).map(|()| label)),
        };
        match outcome {
            Ok(label) => *outcomes.entry(label).or_default() += 1,
            Err(reason) => {
                *outcomes.entry("unexplained".to_owned()).or_default() += 1;
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                unexplained.push(format!("{} {name}: {reason}", file_sha256(path)));
            }
        }
    }

    eprintln!("files: {}", files.len());
    for (label, count) in &outcomes {
        eprintln!("{label}: {count}");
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
