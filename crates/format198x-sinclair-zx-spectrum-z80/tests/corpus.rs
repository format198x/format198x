// SPDX-License-Identifier: GPL-2.0-or-later
//
// The expected listing restates the report code of a tool from fuse-utils, so this
// file keeps that licence and the published package leaves it out.

//! Real snapshots: every `.z80` file in a directory, read by this crate and
//! by libspectrum, through Fuse's `snapdump`.
//!
//! Gerton Lunter's format, as the World of Spectrum format page describes
//! it, decides what a file holds. For every file this crate reads, the test
//! builds the listing `snapdump` should print from what this crate decoded:
//! the machine (from this crate's [`Z80Snapshot::machine`] and
//! [`Z80Snapshot::interface`]), every register, the interrupt state, the
//! border, the T-state counter, the paging ports, the AY registers, the
//! joystick, the peripherals and every memory page's SHA-1. It must match
//! `snapdump`'s, line for line, apart from the file name. The snapshot must
//! also survive being written and read back, compressed and not.
//!
//! The expected listing follows libspectrum's own reading where the format
//! leaves it a choice:
//!
//! - a SamRam loads as a 48K, and the M.G.T. interface shows as a +D only
//!   when byte 83 says it is one;
//! - a 48K's pages 8, 4 and 5 are RAM pages 5, 2 and 0, a 128K's page `n` is
//!   RAM page `n - 3`, and ROM pages and the Multiface page are dropped;
//! - byte 37 bit 2 alone means a Melodik, with bit 6 a Fuller box;
//! - a version 3 "user defined" joystick is a Sinclair 2 when its keys are
//!   that joystick's, and no joystick otherwise.
//!
//! Differences the two readers are known to have, each described by its
//! mechanism rather than by file:
//!
//! - **Something libspectrum does not know.** libspectrum refuses a
//!   hardware mode or M.G.T. type it has no machine for, an extension length
//!   other than 23, 54 or 55, and a page numbered 0 or above 18. Accepted
//!   when the test predicts the refusal from the file's own bytes.
//! - **Byte 12 is `$FF`.** The format says to read it as 1, for files old
//!   writers made, and this crate does. libspectrum does not, so it sees a
//!   border of 7 and, in version 1, compressed memory. Accepted when
//!   libspectrum's listing differs only in that border, or, in version 1,
//!   when it refuses the file.
//!
//! - **A block that decompresses short of 16K.** This crate refuses the
//!   file. libspectrum does not check a block's length: it keeps the short
//!   page and hashes 16K from it, bytes the file never held. Accepted when
//!   this crate's refusal is that a page came out short.
//!
//! Any other damage must be refused by this crate as well: a memory block
//! cut short, a version 1 image with no end marker, not 48K long or with
//! bytes after it, and a page stored twice. The test predicts each from the
//! file's own bytes, and a damaged file this crate reads fails it.
//!
//! Anything else fails the test, listing each file's SHA-256 and name.
//!
//! Ignored by default: the corpus is real media, never committed. Set
//! `FORMAT198X_SPECTRUM_Z80_CORPUS` to a directory of `.z80` files and
//! `SNAPDUMP` to Fuse's `snapdump` (or put it on `PATH`), or run
//! `scripts/check-corpus.py --check spectrum-z80`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use format198x_sinclair_zx_spectrum_z80::{
    Interface, Machine, SLT_LEVEL, SLT_SCREEN, SltBlock, Version, Z80Error, Z80Snapshot,
};

const CORPUS_ENV: &str = "FORMAT198X_SPECTRUM_Z80_CORPUS";
const PAGE: usize = 0x4000;

// What libspectrum holds for a value a file does not set.
const LIB_TSTATES: u32 = 69_664;
const LIB_PORT_7FFD: u8 = 0x07;
const LIB_PORT_1FFD: u8 = 0x08;
const LIB_AY_REGISTER: u8 = 0x0E;

/// A machine as libspectrum models it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LibMachine {
    M16,
    M48,
    M128,
    Plus2,
    Plus2A,
    Plus3,
    Pentagon,
    Scorpion,
    Tc2048,
    Tc2068,
    Ts2068,
}

impl LibMachine {
    fn name(self) -> &'static str {
        match self {
            Self::M16 => "Spectrum 16K",
            Self::M48 => "Spectrum 48K",
            Self::M128 => "Spectrum 128K",
            Self::Plus2 => "Spectrum +2",
            Self::Plus2A => "Spectrum +2A",
            Self::Plus3 => "Spectrum +3",
            Self::Pentagon => "Pentagon 128K",
            Self::Scorpion => "Scorpion ZS 256",
            Self::Tc2048 => "Timex TC2048",
            Self::Tc2068 => "Timex TC2068",
            Self::Ts2068 => "Timex TS2068",
        }
    }

    fn ay(self) -> bool {
        !matches!(self, Self::M16 | Self::M48 | Self::Tc2048)
    }

    fn memory_128(self) -> bool {
        matches!(
            self,
            Self::M128 | Self::Plus2 | Self::Plus2A | Self::Plus3 | Self::Pentagon | Self::Scorpion
        )
    }

    fn memory_plus3_or_scorpion(self) -> bool {
        matches!(self, Self::Plus2A | Self::Plus3 | Self::Scorpion)
    }

    fn timex(self) -> bool {
        matches!(self, Self::Tc2048 | Self::Tc2068 | Self::Ts2068)
    }

    /// T-states in a frame, from libspectrum's timing table.
    fn frame(self) -> u32 {
        match self {
            Self::M128 | Self::Plus2 | Self::Plus2A | Self::Plus3 => 70_908,
            Self::Pentagon => 71_680,
            Self::Ts2068 => 58_688,
            _ => 69_888,
        }
    }
}

/// The machine libspectrum loads for one this crate names, or why it
/// refuses it.
fn lib_machine(machine: Machine) -> Result<LibMachine, String> {
    Ok(match machine {
        Machine::Spectrum16K => LibMachine::M16,
        Machine::Spectrum48K | Machine::SamRam => LibMachine::M48,
        Machine::Spectrum128K => LibMachine::M128,
        Machine::SpectrumPlus2 => LibMachine::Plus2,
        Machine::SpectrumPlus2A => LibMachine::Plus2A,
        Machine::SpectrumPlus3 => LibMachine::Plus3,
        Machine::Pentagon128 => LibMachine::Pentagon,
        Machine::Scorpion256 => LibMachine::Scorpion,
        Machine::Tc2048 => LibMachine::Tc2048,
        Machine::Tc2068 => LibMachine::Tc2068,
        Machine::Ts2068 => LibMachine::Ts2068,
        other => {
            return Err(format!("unknown: a hardware mode for a {other:?}"));
        }
    })
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// How many bytes libspectrum's decompressor makes of a block.
fn lib_decompressed_len(data: &[u8]) -> usize {
    let (mut i, mut out) = (0, 0);
    while i < data.len() {
        if i + 1 < data.len() && data[i] == 0xED && data[i + 1] == 0xED {
            out += usize::from(data.get(i + 2).copied().unwrap_or(0));
            i += 4;
        } else {
            out += 1;
            i += 1;
        }
    }
    out
}

/// Where libspectrum finds a version 1 image's end marker: the first
/// `00 ED ED 00` in the bytes, wherever it falls.
fn lib_v1_end(data: &[u8]) -> Option<usize> {
    data.windows(4)
        .position(|w| w == [0x00, 0xED, 0xED, 0x00])
        .map(|at| at + 4)
}

/// The lines `snapdump` should print for a file this crate reads, or why
/// libspectrum should refuse it: something it does not know (`unknown:`),
/// or damage this crate should itself have refused (`damaged:`).
#[allow(clippy::too_many_lines)]
fn expected(snap: &Z80Snapshot, raw: &[u8]) -> Result<Vec<String>, String> {
    let ext = &snap.extension;
    // The version libspectrum sees, from the extension length.
    let lib_version = match snap.version {
        Version::V1 => 1,
        _ => match u16_at(raw, 30) {
            23 => 2,
            54 | 55 => 3,
            other => return Err(format!("unknown: an extension length of {other}")),
        },
    };
    let machine = lib_machine(snap.machine())?;
    let interface1 = snap.interface() == Some(Interface::Interface1);
    let plusd = if snap.interface() == Some(Interface::Mgt) {
        match ext[49] {
            0 | 1 => false,
            16 => true,
            other => return Err(format!("unknown: an M.G.T. type of {other}")),
        }
    } else {
        false
    };
    let flags = ext.get(3).copied().unwrap_or(0);
    let fuller = lib_version > 1 && flags & 0x44 == 0x44;
    let melodik = lib_version > 1 && !fuller && flags & 0x04 != 0;

    // Memory: (RAM page, file page index), plus the interface ROM pages.
    let mut ram: BTreeMap<usize, usize> = BTreeMap::new();
    let mut interface_page = None;
    if lib_version == 1 {
        let data = &raw[30..];
        let end = if raw[12] & 0x20 != 0 {
            let end = lib_v1_end(data).ok_or("damaged: a version 1 image with no end marker")?;
            if lib_decompressed_len(&data[..end - 4]) != 3 * PAGE {
                return Err("damaged: a version 1 image that does not come to 48K".to_owned());
            }
            end
        } else {
            3 * PAGE
        };
        if data.len() > end {
            return Err("damaged: bytes after the version 1 image".to_owned());
        }
        // Pages 8, 4 and 5 are at $4000, $8000 and $C000.
        for (index, (number, _)) in snap.pages.iter().enumerate() {
            let at = match number {
                8 => 5,
                4 => 2,
                _ => 0,
            };
            ram.insert(at, index);
        }
    } else {
        let mut at = 32 + usize::from(u16_at(raw, 30));
        let mut index = 0;
        let mut short = false;
        while at < raw.len() {
            if raw.len() - at < 3 {
                return Err("damaged: a memory block cut short".to_owned());
            }
            let length = usize::from(u16_at(raw, at));
            let number = usize::from(raw[at + 2]);
            // SLT data ends the memory blocks.
            if length == 0 && number == 0 && raw[at..].starts_with(b"\0\0\0SLT") {
                break;
            }
            let decompressed = if length == 0xFFFF {
                if raw.len() - at - 3 < PAGE {
                    return Err("damaged: a memory block cut short".to_owned());
                }
                at += 3 + PAGE;
                PAGE
            } else {
                if raw.len() - at - 3 < length {
                    return Err("damaged: a memory block cut short".to_owned());
                }
                let made = lib_decompressed_len(&raw[at + 3..at + 3 + length]);
                at += 3 + length;
                made
            };
            short |= decompressed < PAGE;
            if number == 0 || number > 18 {
                return Err(format!("unknown: a page numbered {number}"));
            }
            if number == 1 && (interface1 || plusd) {
                interface_page = Some(index);
            } else if number >= 3 && !(number == 11 && machine != LibMachine::Scorpion) {
                let page = if machine.memory_128() {
                    number
                } else {
                    match number {
                        3 => {
                            index += 1;
                            continue;
                        }
                        4 => 5,
                        5 => 3,
                        n => n,
                    }
                };
                if ram.insert(page - 3, index).is_some() {
                    return Err("damaged: a page stored twice".to_owned());
                }
            }
            index += 1;
        }
        if short {
            return Err("damaged: a block that decompresses short of 16K".to_owned());
        }
        if index != snap.pages.len() {
            return Err(format!(
                "UNEXPECTED: {index} blocks in the file, {} decoded",
                snap.pages.len()
            ));
        }
    }

    let slt: &[SltBlock] = snap.slt.as_deref().unwrap_or_default();
    let mut seen_levels = std::collections::BTreeSet::new();
    let mut screens = 0;
    for block in slt {
        match block.kind {
            SLT_LEVEL if block.id >= 0x100 => {
                return Err(format!("unknown: an SLT level numbered {}", block.id));
            }
            SLT_LEVEL if !seen_levels.insert(block.id) => {
                return Err(format!("unknown: SLT level {} stored twice", block.id));
            }
            SLT_LEVEL => {}
            SLT_SCREEN => {
                screens += 1;
                if screens > 1 {
                    return Err("unknown: two SLT loading screens".to_owned());
                }
                if block.expand().len() != 6912 {
                    return Err("unknown: an SLT loading screen not 6,912 bytes".to_owned());
                }
            }
            other => return Err(format!("unknown: an SLT data type of {other}")),
        }
    }

    let mut lines: Vec<String> = Vec::new();
    let mut line = |text: String| lines.push(text);
    let r = snap.registers;
    line(format!("machine: {}", machine.name()));
    line(String::new());
    line("REGISTERS".to_owned());
    for (name, value) in [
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
        line(format!("{name}0x{value:04X}"));
    }
    line(format!("I:   0x{:02X}", r.i));
    line(format!("R:   0x{:02X}", r.r));
    line("meptr:  0x0000".to_owned());
    line(format!("IFF1:   {}", u8::from(r.iff1)));
    line(format!("IFF2:   {}", u8::from(r.iff2)));
    line(format!("IM:     {}", r.im));
    line("halted: 0".to_owned());
    line("last instruction EI: 0".to_owned());
    line("last instruction set flags: 0".to_owned());
    line(String::new());
    line("RAM PAGES".to_owned());
    for (&page, &index) in &ram {
        line(format!(
            "ram_page_{page} size: 0x4000, sha1: {}",
            sha1(&snap.pages[index].1)
        ));
    }
    line(String::new());
    line("PERIPHERAL STATUS".to_owned());
    let tstates = if lib_version == 3 {
        let quarter = machine.frame() / 4;
        let low = u32::from(u16_at(ext, 21));
        let high = u32::from(ext[23]);
        let t = ((high + 1) % 4 + 1)
            .wrapping_mul(quarter)
            .wrapping_sub(low + 1);
        if t >= quarter * 4 { 0 } else { t }
    } else {
        LIB_TSTATES
    };
    line(format!("tstates: {tstates}"));
    line("late timings: 0".to_owned());
    line(format!("ULA: {:02X}", snap.border));
    let port_128 = if lib_version > 1 && machine.memory_128() {
        ext[1]
    } else {
        LIB_PORT_7FFD
    };
    line(format!("128 mem: 0x{port_128:02X}"));
    let port_plus3 = if ext.len() == 53 && machine.memory_plus3_or_scorpion() {
        ext[52]
    } else {
        LIB_PORT_1FFD
    };
    line(format!("+3 mem: 0x{port_plus3:02X}"));
    let (hsr, dec) = if lib_version > 1 && machine.timex() {
        (ext[1], ext[2])
    } else {
        (0, 0)
    };
    if machine.timex() || hsr != 0 {
        line(format!("Timex SCLD hsr: 0x{hsr:02X}"));
    }
    if machine.timex() || dec != 0 {
        line(format!("Timex SCLD dec: 0x{dec:02X}"));
    }
    if machine.ay() || fuller || melodik {
        let (register, registers) = if lib_version > 1 {
            (ext[4], ext[5..21].to_vec())
        } else {
            (LIB_AY_REGISTER, vec![0; 16])
        };
        line(format!("AY: 0x{register:02X}"));
        let mut text = "AY registers:".to_owned();
        for value in registers {
            let _ = write!(text, " {value:02X}");
        }
        line(text);
    }
    // SLT data. `snapdump` lists it only when there is level data.
    let levels: BTreeMap<u16, &SltBlock> = slt
        .iter()
        .filter(|block| block.kind == SLT_LEVEL)
        .map(|block| (block.id, block))
        .collect();
    if !levels.is_empty() {
        line(String::new());
        line("SLT".to_owned());
        if let Some(screen) = slt.iter().find(|block| block.kind == SLT_SCREEN) {
            line(format!("slt screen level: {}", screen.id));
            line(format!(
                "slt_screen size: 0x1B00, sha1: {}",
                sha1(&screen.expand())
            ));
        }
        for (id, block) in levels {
            let data = block.expand();
            line(format!(
                "slt_level_{id} size: 0x{:04X}, sha1: {}",
                data.len(),
                sha1(&data)
            ));
        }
    }
    // The joystick: bits 6 and 7 of byte 29.
    let kind = snap.emulator_flags >> 6;
    let sinclair_2_keys = [0x03, 0x0F, 0x03, 0x08, 0x03, 0x04, 0x03, 0x02, 0x03, 0x01];
    let joystick = match (lib_version, kind) {
        (_, 0) => Some("Cursor"),
        (_, 1) => Some("Kempston"),
        (3, 2) if ext[29..39] == sinclair_2_keys => Some("Sinclair 2"),
        (3, 2) => None,
        (_, 2) => Some("Sinclair 2"),
        _ => Some("Sinclair 1"),
    };
    if let Some(name) = joystick {
        line("Joysticks: 1".to_owned());
        line(format!("Joystick 0 Type: {name}"));
        let inputs = if lib_version == 1 { 0 } else { 3 };
        line(format!("Joystick 0 Inputs: {inputs}"));
    } else {
        line("Joysticks: 0".to_owned());
    }
    let mut peripherals = Vec::new();
    if plusd {
        peripherals.push("+D");
    }
    if fuller {
        peripherals.push("Fuller box");
    }
    if interface1 {
        peripherals.push("Interface I");
    }
    if snap.emulator_flags & 0x04 != 0 {
        peripherals.push("Keyboard issue 2");
    }
    if melodik {
        peripherals.push("Melodik");
    }
    line(format!("Peripherals: {}", peripherals.join(", ")));
    let rom = interface_page.map(|index| &snap.pages[index].1);
    if plusd {
        line(String::new());
        line("+D".to_owned());
        line(format!("+D paged: {}", u8::from(ext[25] != 0)));
        line("+D custom rom: 0".to_owned());
        if let Some(data) = rom {
            line(format!(
                "plusd_rom size: 0x2000, sha1: {}",
                sha1(&data[..0x2000])
            ));
            line(format!(
                "plusd_ram size: 0x2000, sha1: {}",
                sha1(&data[0x2000..])
            ));
        }
        for text in [
            "+D control register B: 0",
            "+D direction: 0",
            "+D drive count: 0",
            "+D track:  0x00",
            "+D sector: 0x00",
            "+D data:   0x00",
            "+D status: 0x00",
        ] {
            line(text.to_owned());
        }
    }
    if interface1 {
        line(String::new());
        line("INTERFACE I".to_owned());
        line("Interface I paged: 0".to_owned());
        line(format!(
            "Interface I custom rom: {}",
            u8::from(rom.is_some())
        ));
        if let Some(data) = rom {
            line(format!(
                "Interface_I_rom size: 0x4000, sha1: {}",
                sha1(data)
            ));
        }
        line("Interface I microdrive count: 8".to_owned());
    }
    line(String::new());
    Ok(lines)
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

/// Whether the snapshot writes and reads back unchanged, compressed and not.
fn round_trips(snap: &Z80Snapshot) -> Result<(), String> {
    for compress in [true, false] {
        let bytes = snap
            .encode(compress)
            .map_err(|e| format!("does not encode: {e}"))?;
        let back = Z80Snapshot::parse(&bytes).map_err(|e| format!("does not reread: {e}"))?;
        if back != *snap {
            return Err(format!("rereads differently (compress {compress})"));
        }
    }
    Ok(())
}

/// An error's kind: its variant, without the numbers that make each one
/// unique.
fn kind(error: &Z80Error) -> String {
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
#[ignore = "needs a Z80 corpus and Fuse's snapdump; set FORMAT198X_SPECTRUM_Z80_CORPUS"]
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
            path.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("z80") || ext.eq_ignore_ascii_case("slt")
            })
        })
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no .z80 or .slt files in {}",
        corpus.display()
    );

    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let mut machines: BTreeMap<String, usize> = BTreeMap::new();
    let mut unexplained = Vec::new();

    for path in &files {
        let raw = std::fs::read(path).expect("corpus file");
        let ours = Z80Snapshot::parse(&raw);
        let output = Command::new(&snapdump)
            .arg(path)
            .output()
            .unwrap_or_else(|e| panic!("run {snapdump}: {e}"));
        let listing = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let theirs_ok = output.status.success();

        let outcome = match &ours {
            Err(Z80Error::PageLength { len, .. }) if theirs_ok && *len < PAGE => Ok(
                "a block decompresses short of 16K: this crate refuses it, libspectrum keeps \
                 the short page"
                    .to_owned(),
            ),
            Err(error) if theirs_ok => Err(format!("only libspectrum reads it; we say {error}")),
            Err(error) => Ok(format!("both refuse; we say {}", kind(error))),
            Ok(snap) => {
                *machines
                    .entry(format!("{:?} {:?}", snap.version, snap.machine()))
                    .or_default() += 1;
                let compared = match (expected(snap, &raw), theirs_ok) {
                    // libspectrum reads byte 12 as stored: bits 1 to 3 give
                    // it a border of 7, and in version 1 bit 5 tells it the
                    // memory is compressed.
                    _ if raw[12] == 0xFF && snap.version == Version::V1 => {
                        if theirs_ok {
                            Err("byte 12 is $FF in version 1, yet libspectrum reads it".to_owned())
                        } else {
                            Ok(
                                "byte 12 is $FF in version 1: libspectrum takes the memory for \
                                compressed and refuses it"
                                    .to_owned(),
                            )
                        }
                    }
                    (Ok(mut want), true) if raw[12] == 0xFF => {
                        let border = want
                            .iter_mut()
                            .find(|line| line.starts_with("ULA: "))
                            .expect("a border line");
                        *border = "ULA: 07".to_owned();
                        compare(&want, &listing).map(|()| {
                            "byte 12 is $FF: agree, but for libspectrum's border of 7".to_owned()
                        })
                    }
                    (Err(reason), false) => match reason.split_once(": ") {
                        Some(("unknown", what)) => {
                            Ok(format!("libspectrum refuses what it does not know: {what}"))
                        }
                        _ => Err(format!("this crate reads a damaged file: {reason}")),
                    },
                    (Err(reason), true) => Err(format!(
                        "libspectrum reads it, though we expected it to refuse {reason}"
                    )),
                    (Ok(_), false) => Err(format!(
                        "only this crate reads it; snapdump says {}",
                        stderr.trim()
                    )),
                    (Ok(want), true) => compare(&want, &listing).map(|()| "agree".to_owned()),
                };
                compared.and_then(|label| round_trips(snap).map(|()| label))
            }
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
    for (machine, count) in &machines {
        eprintln!("read as {machine}: {count}");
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
