//! Real snapshots: every `.szx` file in a directory, read by this crate and
//! by libspectrum, through Fuse's `snapdump`.
//!
//! Spectaculator's ZX-State specification decides what a file holds: a
//! header naming the machine, then chunks. This crate keeps every chunk as
//! stored and reads four of them. For every file it reads, the test builds
//! the lines `snapdump` prints from those four, from what this crate
//! decoded:
//!
//! - the machine, from the header;
//! - every register, IFF1, IFF2, the interrupt mode, `MEMPTR`, the halted
//!   and last-instruction flags and the T-state count (`Z80R`);
//! - the border with the last `$FE` write, `$7FFD` and `$1FFD` (`SPCR`);
//! - every RAM page's SHA-1, inflated where it is compressed (`RAMP`);
//! - the selected AY register and all sixteen (`AY\0\0`).
//!
//! `snapdump`'s lines for those fields must match, in order. The file must
//! also write back byte for byte, which covers every chunk this crate keeps
//! without reading.
//!
//! The expected lines follow libspectrum where the specification leaves it
//! a choice: a field a chunk's version predates keeps libspectrum's default,
//! `$1FFD` is listed only for the machines that have it, and the AY lines
//! appear for a machine with an AY chip, a Fuller Box or a Melodik.
//!
//! One difference the two readers are known to have, described by its
//! mechanism rather than by file:
//!
//! - **A file written by libspectrum 0.5.0 or earlier.** That writer stored
//!   F before A in `Z80R`, against the specification, and libspectrum
//!   swaps them back when the file's `CRTR` chunk names such a version.
//!   This crate reads the bytes where the specification puts them.
//!   Accepted only when the listing then matches with A and F swapped.
//!
//! Ignored by default: the corpus is real media, never committed. Set
//! `FORMAT198X_SPECTRUM_SZX_CORPUS` to a directory of `.szx` files and
//! `SNAPDUMP` to Fuse's `snapdump` (or put it on `PATH`), or run
//! `scripts/check-corpus.py --check spectrum-szx`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use format198x_sinclair_zx_spectrum_szx::{Szx, SzxError};

const CORPUS_ENV: &str = "FORMAT198X_SPECTRUM_SZX_CORPUS";

// What libspectrum holds for a value a file does not set.
const LIB_PORT_1FFD: u8 = 0x08;
const LIB_AY_REGISTER: u8 = 0x0E;

/// The lines of `snapdump`'s listing this test compares.
const COMPARED: &[&str] = &[
    "machine: ",
    "PC:",
    "SP:",
    "AF:",
    "AF':",
    "BC:",
    "BC':",
    "DE:",
    "DE':",
    "HL:",
    "HL':",
    "IX:",
    "IY:",
    "I:",
    "R:",
    "meptr:",
    "IFF1:",
    "IFF2:",
    "IM:",
    "halted:",
    "last instruction EI:",
    "last instruction set flags:",
    "ram_page_",
    "tstates:",
    "ULA:",
    "128 mem:",
    "+3 mem:",
    "AY:",
    "AY registers:",
];

/// A machine libspectrum names for an SZX machine id, with whether it has
/// an AY chip and a `$1FFD` port.
fn machine(id: u8) -> Option<(&'static str, bool, bool)> {
    Some(match id {
        0 => ("Spectrum 16K", false, false),
        1 => ("Spectrum 48K", false, false),
        2 => ("Spectrum 128K", true, false),
        3 => ("Spectrum +2", true, false),
        4 => ("Spectrum +2A", true, true),
        5 => ("Spectrum +3", true, true),
        6 => ("Spectrum +3e", true, true),
        7 => ("Pentagon 128K", true, false),
        8 => ("Timex TC2048", false, false),
        9 => ("Timex TC2068", true, false),
        10 => ("Scorpion ZS 256", true, true),
        11 => ("Spectrum SE", true, false),
        12 => ("Timex TS2068", true, false),
        13 => ("Pentagon 512K", true, false),
        14 => ("Pentagon 1024K", true, true),
        15 => ("Spectrum 48K (NTSC)", false, false),
        16 => ("Spectrum 128Ke", true, true),
        _ => return None,
    })
}

/// The compared lines `snapdump` should print for a file this crate reads,
/// or why libspectrum refuses it.
fn expected(szx: &Szx) -> Result<Vec<String>, String> {
    let (name, ay_chip, port_1ffd) =
        machine(szx.machine_id).ok_or(format!("a machine id of {}", szx.machine_id))?;
    let version = u16::from(szx.major) << 8 | u16::from(szx.minor);
    let r = szx
        .z80_registers()
        .map_err(|e| format!("this crate cannot read Z80R: {e}"))?
        .ok_or("no Z80R chunk")?;
    let timing = r.timing.ok_or("a Z80R chunk shorter than 37 bytes")?;
    let mut lines = Vec::new();
    let mut line = |text: String| lines.push(text);
    line(format!("machine: {name}"));
    for (label, value) in [
        ("PC:  ", r.pc),
        ("SP:  ", r.sp),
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
        line(format!("{label}0x{value:04X}"));
    }
    line(format!("I:   0x{:02X}", r.i));
    line(format!("R:   0x{:02X}", r.r));
    let memptr = if version >= 0x0104 { timing.memptr } else { 0 };
    line(format!("meptr:  0x{memptr:04X}"));
    line(format!("IFF1:   {}", u8::from(r.iff1)));
    line(format!("IFF2:   {}", u8::from(r.iff2)));
    line(format!("IM:     {}", r.im));
    let flags = if version >= 0x0101 { timing.flags } else { 0 };
    line(format!("halted: {}", u8::from(flags & 0x02 != 0)));
    line(format!(
        "last instruction EI: {}",
        u8::from(flags & 0x01 != 0)
    ));
    line(format!(
        "last instruction set flags: {}",
        u8::from(flags & 0x04 != 0)
    ));
    let mut pages = BTreeMap::new();
    for page in szx
        .ram_pages()
        .map_err(|e| format!("this crate cannot read RAMP: {e}"))?
    {
        let data = page
            .page()
            .map_err(|e| format!("this crate cannot read a RAM page: {e}"))?;
        pages.insert(page.bank, sha1(&data));
    }
    for (bank, hash) in pages {
        line(format!("ram_page_{bank} size: 0x4000, sha1: {hash}"));
    }
    line(format!("tstates: {}", timing.cycles_start));
    let s = szx
        .spectrum_registers()
        .map_err(|e| format!("this crate cannot read SPCR: {e}"))?
        .ok_or("no SPCR chunk")?;
    let fe = if version >= 0x0101 {
        s.port_fe & 0xF8
    } else {
        0
    };
    line(format!("ULA: {:02X}", (s.border & 0x07) | fe));
    line(format!("128 mem: 0x{:02X}", s.port_7ffd));
    let plus3 = if port_1ffd {
        s.port_1ffd_or_eff7
    } else {
        LIB_PORT_1FFD
    };
    line(format!("+3 mem: 0x{plus3:02X}"));
    let ay = szx
        .ay()
        .map_err(|e| format!("this crate cannot read AY: {e}"))?;
    let extra_chip = ay.is_some_and(|ay| ay.flags & 0x03 != 0);
    if ay_chip || extra_chip {
        let (register, registers) = ay.map_or((LIB_AY_REGISTER, [0; 16]), |ay| {
            (ay.current_register, ay.registers)
        });
        line(format!("AY: 0x{register:02X}"));
        let mut text = "AY registers:".to_owned();
        for value in registers {
            let _ = write!(text, " {value:02X}");
        }
        line(text);
    }
    Ok(lines)
}

/// Whether the `CRTR` chunk names a libspectrum that wrote F before A:
/// 0.5.0 or earlier, as libspectrum itself decides.
fn written_by_old_libspectrum(szx: &Szx) -> bool {
    let Some(chunk) = szx.chunk(*b"CRTR") else {
        return false;
    };
    let text = String::from_utf8_lossy(&chunk.data);
    let Some((_, rest)) = text.split_once("libspectrum: ") else {
        return false;
    };
    let parts: Vec<u32> = rest
        .split(|c: char| !c.is_ascii_digit())
        .take(3)
        .map_while(|n| n.parse().ok())
        .collect();
    matches!(parts[..], [0, minor, patch] if minor < 5 || (minor == 5 && patch == 0))
}

/// The expected lines with A and F swapped in AF and AF'.
fn with_af_swapped(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .map(|line| {
            for label in ["AF:  0x", "AF': 0x"] {
                if let Some(hex) = line.strip_prefix(label)
                    && let Ok(value) = u16::from_str_radix(hex, 16)
                {
                    return format!("{label}{:04X}", value.swap_bytes());
                }
            }
            line.clone()
        })
        .collect()
}

/// Whether `snapdump`'s compared lines are the expected ones.
fn compare(expected: &[String], listing: &str) -> Result<(), String> {
    let theirs: Vec<&str> = listing
        .lines()
        .filter(|line| COMPARED.iter().any(|prefix| line.starts_with(prefix)))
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
            "snapdump printed {} compared lines, we expected {}",
            theirs.len(),
            expected.len()
        ))
    }
}

/// An error's kind: its variant, without the details that make each one
/// unique.
fn kind(error: &SzxError) -> String {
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
#[ignore = "needs an SZX corpus and Fuse's snapdump; set FORMAT198X_SPECTRUM_SZX_CORPUS"]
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
                .is_some_and(|ext| ext.eq_ignore_ascii_case("szx"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .szx files in {}", corpus.display());

    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let mut unexplained = Vec::new();

    for path in &files {
        let raw = std::fs::read(path).expect("corpus file");
        let ours = Szx::parse(&raw);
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
            Ok(szx) => match (expected(szx), theirs_ok) {
                (Err(reason), true) => Err(format!(
                    "libspectrum reads it, though we expected it to refuse: {reason}"
                )),
                (Err(reason), false) => Err(format!(
                    "both refuse, but this crate read it ({reason}); snapdump says {}",
                    stderr.trim()
                )),
                (Ok(_), false) => Err(format!(
                    "only this crate reads it; snapdump says {}",
                    stderr.trim()
                )),
                (Ok(want), true) => match compare(&want, &listing) {
                    Err(_) if written_by_old_libspectrum(szx) => {
                        compare(&with_af_swapped(&want), &listing).map(|()| {
                            "written by libspectrum 0.5.0 or earlier: agree with A and F swapped"
                                .to_owned()
                        })
                    }
                    other => other.map(|()| "agree".to_owned()),
                },
            }
            .and_then(|label| match szx.encode() {
                Ok(bytes) if bytes == raw => Ok(label),
                Ok(_) => Err("does not write back byte for byte".to_owned()),
                Err(e) => Err(format!("does not encode: {e}")),
            }),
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
