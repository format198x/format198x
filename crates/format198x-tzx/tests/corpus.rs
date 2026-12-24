// SPDX-License-Identifier: GPL-2.0-or-later
//
// The expected listing restates the report code of a tool from fuse-utils, so this
// file keeps that licence and the published package leaves it out.

//! Real tapes: every `.tzx` file in a directory, read by this crate and by
//! libspectrum, through Fuse's `tzxlist`.
//!
//! The TZX specification decides how a file is framed: a signature, a
//! version, and blocks, each an ID byte followed by a body whose length its
//! own fields give. For every file the two readers must agree on the block
//! IDs in order, and on everything `tzxlist` prints for each block, byte for
//! byte, apart from its type name and its playing time. The expected listing
//! is built from this crate's payloads at the offsets TZX 1.20 gives:
//!
//! - `$10`: data length, pause, and `tzxlist`'s reading of the data: a
//!   header's fields and name, or the data length, then the checksum;
//! - `$11`, `$14`: pilot, sync and bit timings, data length, bits in the
//!   last byte and pause;
//! - `$12`, `$13`: pulse counts and every pulse length;
//! - `$15`: data length, bits in the last byte, sample length and pause;
//! - `$19`: pause, both symbol tables (sizes, and each symbol's type and
//!   pulses) and every pilot repeat;
//! - `$20`: pause; `$23`: jump offset; `$24`: loop count; `$2B`: level;
//! - `$21`, `$30`, `$31`, `$32`: texts, labels and the message time;
//! - `$28`: every choice's offset and text;
//! - `$33`: every hardware entry; `$35`: the description and data length.
//!
//! The file must also write back byte for byte, which covers the bytes
//! `tzxlist` does not print: data, `$19`'s data stream, and the bodies of
//! `$35` blocks.
//!
//! Texts are compared as raw bytes. The test runs `tzxlist` in the C locale,
//! where it cannot convert
//! a byte above 127 and prints the text unconverted; libspectrum stops a
//! text at its first NUL and turns each carriage return into a line feed,
//! and the expected listing does the same.
//!
//! Differences the two readers are known to have, each described by its
//! mechanism rather than by file:
//!
//! - **A concatenation block (`$5A`).** libspectrum skips it without making
//!   a block, so it is left out of this crate's side before comparing.
//! - **The last byte's bit count.** libspectrum reads a count of 0 as "the
//!   byte before is the last, with all 8 bits", dropping one byte from the
//!   length (for `$14`, only when more than one byte remains), and lists a
//!   count above 8 as 8. The expected listing applies the same rule.
//! - **A ZIP archive named `.tzx`.** libspectrum unpacks compressed files
//!   before reading them; this crate reads only TZX bytes. Accepted when the
//!   file starts with a ZIP signature and this crate refuses its header.
//! - **A block libspectrum does not read.** libspectrum refuses a file
//!   containing a block it has no reader for (`$26` and `$27` among them).
//!   Accepted when its error names a block ID that this crate found.
//!
//! Anything else fails the test, listing each file's SHA-256 and name.
//!
//! Ignored by default: the corpus is real media, never committed. Set
//! `FORMAT198X_SPECTRUM_TZX_CORPUS` to a directory of `.tzx` files and
//! `TZXLIST` to Fuse's `tzxlist` (or put it on `PATH`), or run
//! `scripts/check-corpus.py --check spectrum-tzx`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::process::Command;

use format198x_tzx::{Block, Error, Tzx, decode, encode};

const CORPUS_ENV: &str = "FORMAT198X_SPECTRUM_TZX_CORPUS";

/// One block as `tzxlist` lists it: its ID and everything it prints for the
/// block after the duration line, raw.
#[derive(PartialEq, Eq)]
struct Listed {
    id: u8,
    body: Vec<u8>,
}

impl fmt::Debug for Listed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "${:02X} {:?}",
            self.id,
            String::from_utf8_lossy(&self.body)
        )
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn after_line(bytes: &[u8]) -> &[u8] {
    find(bytes, b"\n").map_or(&[], |at| &bytes[at + 1..])
}

/// The blocks `tzxlist` lists, in order.
fn listed_blocks(listing: &[u8]) -> Vec<Listed> {
    let mut rest = listing;
    let total = b"Total tape duration:";
    let end = (0..rest.len().saturating_sub(total.len()))
        .rev()
        .find(|&at| rest[at..].starts_with(total))
        .unwrap_or(rest.len());
    rest = &rest[..end];
    let marker = b"--= Block #";
    let mut sections = Vec::new();
    while let Some(at) = find(rest, marker) {
        rest = &rest[at + marker.len()..];
        let next = find(rest, marker).unwrap_or(rest.len());
        sections.push(&rest[..next]);
        rest = &rest[next..];
    }
    sections
        .into_iter()
        .map(|section| {
            // "N =--", then the block type, then its duration.
            let typed = after_line(section);
            let id = typed
                .strip_prefix(b"  Block type 0x")
                .and_then(|rest| std::str::from_utf8(rest.get(..2)?).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                .unwrap_or_else(|| {
                    panic!("no block type in:\n{}", String::from_utf8_lossy(section))
                });
            let timed = after_line(typed);
            let body = if timed.starts_with(b"  Block duration:") {
                after_line(timed)
            } else {
                timed
            };
            Listed {
                id,
                body: body.to_vec(),
            }
        })
        .collect()
}

fn byte(p: &[u8], at: usize) -> u8 {
    p.get(at).copied().unwrap_or(0)
}

fn u16_at(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([byte(p, at), byte(p, at + 1)])
}

fn u24_at(p: &[u8], at: usize) -> usize {
    usize::from(byte(p, at))
        | usize::from(byte(p, at + 1)) << 8
        | usize::from(byte(p, at + 2)) << 16
}

fn u32_at(p: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([
        byte(p, at),
        byte(p, at + 1),
        byte(p, at + 2),
        byte(p, at + 3),
    ])
}

fn slice(p: &[u8], from: usize, length: usize) -> &[u8] {
    let from = from.min(p.len());
    &p[from..(from + length).min(p.len())]
}

/// A C string: the bytes before the first NUL.
fn c_string(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

/// A TZX text as libspectrum stores it: up to the first NUL, with each
/// carriage return turned into a line feed.
fn text(bytes: &[u8]) -> Vec<u8> {
    c_string(bytes)
        .iter()
        .map(|&b| if b == b'\r' { b'\n' } else { b })
        .collect()
}

/// libspectrum's reading of a data length and last-byte bit count (see the
/// module documentation). `$14` drops a byte only when more than one is left.
fn last_byte(bits: u8, length: usize, strictly_more_than_one: bool) -> (u8, usize) {
    let enough = if strictly_more_than_one {
        length > 1
    } else {
        length >= 1
    };
    let (bits, length) = if bits == 0 && enough {
        (8, length - 1)
    } else {
        (bits, length)
    };
    (bits.min(8), length)
}

/// What `tzxlist` prints about a standard-speed block's data: a header's
/// fields, or the length of anything else, then the checksum.
fn standard_data(out: &mut Vec<u8>, data: &[u8]) {
    let length = data.len();
    let header = length == 19 && data[0] == 0x00;
    if !header {
        // Printed as an unsigned long, so a block shorter than two wraps.
        out.extend(format!("  Datablock length: {}\n", (length as u64).wrapping_sub(2)).bytes());
    }
    if header {
        let word = |at: usize| i32::from(u16_at(data, at));
        let (zxlength, parameter1, parameter2) = (word(12), word(14), word(16));
        out.extend(
            format!(
                "  Block header, zxlength: {zxlength}, parameter1: {parameter1}, parameter2: {parameter2}\n"
            )
            .bytes(),
        );
        out.extend(b"  Raw header:");
        for (i, b) in data.iter().enumerate().take(18).skip(1) {
            out.extend(format!(" {b:02x}").bytes());
            if matches!(i, 1 | 11 | 13 | 15) {
                out.extend(b" |");
            }
        }
        out.push(b'\n');
        let name: Vec<u8> = data[2..12]
            .iter()
            .map(|&b| if (32..127).contains(&b) { b } else { b'?' })
            .collect();
        let letter = (data[15] & 63) + 64;
        match data[1] {
            0 => {
                out.extend(b"  Program: \"");
                out.extend(&name);
                out.push(b'"');
                if parameter1 < 0x2710 {
                    out.extend(format!(" LINE {parameter1}").bytes());
                }
                out.extend(
                    format!(
                        "\n  Length: {zxlength}, includes variable length: {}",
                        zxlength - parameter2
                    )
                    .bytes(),
                );
            }
            1 | 2 => {
                out.extend(if data[1] == 1 {
                    &b"  Number Array: \""[..]
                } else {
                    &b"  Character Array: \""[..]
                });
                out.extend(&name);
                out.extend(b"\" DATA ");
                out.push(letter);
                out.extend(if data[1] == 1 {
                    &b"() "[..]
                } else {
                    &b"$() "[..]
                });
            }
            3 => {
                out.extend(b"  Bytes: \"");
                out.extend(&name);
                out.push(b'"');
                out.extend(if parameter1 == 16384 && zxlength == 6912 {
                    &b" SCREEN$ "[..]
                } else {
                    &b" CODE "[..]
                });
                out.extend(format!(" {parameter1}, {zxlength}").bytes());
            }
            _ => out.extend(b"  Unknown"),
        }
        out.push(b'\n');
    }
    let checksum = data
        .iter()
        .take(length.saturating_sub(1))
        .fold(0, |sum, b| sum ^ b);
    let pass = length > 0 && checksum == data[length - 1];
    out.extend(
        format!(
            "  Checksum: 0x{checksum:02x} ({})\n",
            if pass { "PASS" } else { "FAIL" }
        )
        .bytes(),
    );
}

/// One of a `$19` block's symbol tables, as `tzxlist` dumps it. Returns the
/// offset after the table.
fn symbol_table(
    out: &mut Vec<u8>,
    p: &[u8],
    mut at: usize,
    total: u32,
    pulses: u8,
    symbols: u8,
) -> usize {
    // libspectrum reads 0 as 256 only when the block uses the table.
    let in_table = if symbols == 0 && total > 0 {
        256
    } else {
        usize::from(symbols)
    };
    out.extend(
        format!(
            "    Symbols in block: {total}\n    Max pulses: {pulses}\n    Symbols in table: {in_table}\n"
        )
        .bytes(),
    );
    if total > 0 {
        for i in 0..in_table {
            if at >= p.len() {
                break;
            }
            out.extend(format!("      Symbol {i}: type {}; pulse lengths: ", byte(p, at)).bytes());
            at += 1;
            for _ in 0..pulses {
                out.extend(format!("{} ", u16_at(p, at)).bytes());
                at += 2;
            }
            out.push(b'\n');
        }
    }
    at
}

fn generalised(out: &mut Vec<u8>, p: &[u8]) {
    out.extend(format!("  Pause length: {} ms\n", u16_at(p, 4)).bytes());
    let (pilot, data) = (u32_at(p, 6), u32_at(p, 0x0c));
    out.extend(b"  Pilot table:\n");
    let mut at = symbol_table(out, p, 0x12, pilot, byte(p, 0x0a), byte(p, 0x0b));
    for i in 0..pilot {
        if at >= p.len() {
            break;
        }
        out.extend(
            format!(
                "    Repeat {i:>2}: symbol {} repeated {} times\n",
                byte(p, at),
                u16_at(p, at + 1)
            )
            .bytes(),
        );
        at += 3;
    }
    out.extend(b"  Data table:\n");
    symbol_table(out, p, at, data, byte(p, 0x10), byte(p, 0x11));
}

/// libspectrum's names for the hardware it knows.
fn hardware(kind: u8, id: u8) -> &'static str {
    match (kind, id) {
        (0, 0) => "16K Spectrum",
        (0, 1) => "48K Spectrum/Spectrum +",
        (0, 2) => "48K Spectrum (Issue 1)",
        (0, 3) => "128K Spectrum",
        (0, 4) => "Spectrum +2",
        (0, 5) => "Spectrum +2A/+3",
        (0, _) => "Unknown machine",
        (3, 0) => "AY-3-8192",
        (3, _) => "Unknown sound device",
        (4, 0) => "Kempston joystick",
        (4, 1) => "Cursor/Protek/AGF joystick",
        (4, 2) => "Sinclair joystick (Left)",
        (4, 3) => "Sinclair joystick (Right)",
        (4, 4) => "Fuller joystick",
        (4, _) => "Unknown joystick",
        _ => "Unknown type",
    }
}

/// Appends one printed line.
fn line(out: &mut Vec<u8>, text: impl AsRef<[u8]>) {
    out.extend(text.as_ref());
    out.push(b'\n');
}

/// The lines `tzxlist` prints for a turbo or pure data block's data.
fn data_lines(
    out: &mut Vec<u8>,
    bits: [u16; 2],
    last: u8,
    length: usize,
    pause: u16,
    strict: bool,
) {
    let (last, length) = last_byte(last, length, strict);
    let shown = if last == 0 { 8 } else { last };
    let [bit0, bit1] = bits;
    line(
        out,
        format!("  Data bits are {bit0} (reset) and {bit1} (set) tstates"),
    );
    line(
        out,
        format!("  Data length: {length} bytes ({shown} bits in last byte used)"),
    );
    line(out, format!("  Pause length: {pause} ms"));
}

/// A label followed by a text's raw bytes.
fn text_line(out: &mut Vec<u8>, label: impl AsRef<[u8]>, bytes: &[u8]) {
    out.extend(label.as_ref());
    line(out, bytes);
}

/// What `tzxlist` should print for one of this crate's blocks.
fn expected(block: &Block) -> Listed {
    let p = block.payload();
    let id = block.id();
    let out = &mut Vec::new();
    match id {
        0x10 => {
            let length = usize::from(u16_at(p, 2));
            line(out, format!("  Block length: {length} bytes"));
            standard_data(out, slice(p, 4, length));
            line(out, format!("  Pause length: {} ms", u16_at(p, 0)));
        }
        0x11 => {
            line(
                out,
                format!(
                    "  {} pilot pulses of {} tstates",
                    u16_at(p, 0x0a),
                    u16_at(p, 0)
                ),
            );
            line(
                out,
                format!(
                    "  Sync pulses of {} and {} tstates",
                    u16_at(p, 2),
                    u16_at(p, 4)
                ),
            );
            let bits = [u16_at(p, 6), u16_at(p, 8)];
            data_lines(
                out,
                bits,
                byte(p, 0x0c),
                u24_at(p, 0x0f),
                u16_at(p, 0x0d),
                false,
            );
        }
        0x12 => line(
            out,
            format!("  {} pulses of {} tstates", u16_at(p, 2), u16_at(p, 0)),
        ),
        0x13 => {
            for i in 0..usize::from(byte(p, 0)) {
                line(
                    out,
                    format!("  Pulse {i:>3}: length {} tstates", u16_at(p, 1 + 2 * i)),
                );
            }
        }
        0x14 => {
            let bits = [u16_at(p, 0), u16_at(p, 2)];
            data_lines(out, bits, byte(p, 4), u24_at(p, 7), u16_at(p, 5), true);
        }
        0x15 => {
            let (bits, length) = last_byte(byte(p, 4), u24_at(p, 5), false);
            line(out, format!("  Length: {length} bytes"));
            line(out, format!("  Bits in last byte: {bits}"));
            line(out, format!("  Each bit is {} tstates", u16_at(p, 0)));
            line(out, format!("  Pause length: {} ms", u16_at(p, 2)));
        }
        0x19 => generalised(out, p),
        0x20 => {
            line(out, "  Initial polarity: none specified");
            line(out, format!("  Length: {} ms", u16_at(p, 0)));
        }
        0x21 => text_line(out, "  Name: ", &text(slice(p, 1, usize::from(byte(p, 0))))),
        0x23 => line(out, format!("  Offset: {}", u16_at(p, 0).cast_signed())),
        0x24 => line(out, format!("  Count: {}", u16_at(p, 0))),
        0x28 => {
            let mut at = 3;
            for i in 0..byte(p, 2) {
                let length = usize::from(byte(p, at + 2));
                let label = format!("  Choice {i:>2}: Offset {}: ", u16_at(p, at));
                text_line(out, label, &text(slice(p, at + 3, length)));
                at += 3 + length;
            }
        }
        0x2b => line(
            out,
            format!(
                "  Polarity: {}",
                if byte(p, 4) == 0 { "low" } else { "high" }
            ),
        ),
        0x30 => text_line(
            out,
            "  Comment: ",
            &text(slice(p, 1, usize::from(byte(p, 0)))),
        ),
        0x31 => {
            // libspectrum keeps the time in milliseconds and prints that.
            line(
                out,
                format!("  Display for {} seconds", u32::from(byte(p, 0)) * 1000),
            );
            text_line(
                out,
                "  Comment: ",
                &text(slice(p, 2, usize::from(byte(p, 1)))),
            );
        }
        0x32 => {
            let mut at = 3;
            for _ in 0..byte(p, 2) {
                let label = match byte(p, at) {
                    0 => "  Full Title: ",
                    1 => "   Publisher: ",
                    2 => "      Author: ",
                    3 => "        Year: ",
                    4 => "    Language: ",
                    5 => "    Category: ",
                    6 => "       Price: ",
                    7 => "      Loader: ",
                    8 => "      Origin: ",
                    255 => "     Comment: ",
                    _ => "  (Unknown string):  ",
                };
                let length = usize::from(byte(p, at + 1));
                text_line(out, label, &text(slice(p, at + 2, length)));
                at += 2 + length;
            }
        }
        0x33 => {
            for i in 0..usize::from(byte(p, 0)) {
                let at = 1 + 3 * i;
                let says = match byte(p, at + 2) {
                    0 => "runs",
                    1 => "runs, using hardware",
                    2 => "runs, does not use hardware",
                    3 => "does not run",
                    _ => "",
                };
                let name = hardware(byte(p, at), byte(p, at + 1));
                line(out, format!("  {name}: {says}"));
            }
        }
        0x35 => {
            text_line(out, "  Description: ", c_string(slice(p, 0, 16)));
            line(out, format!("       Length: {} bytes", u32_at(p, 16)));
        }
        // $22, $25 and $2A print nothing of their own.
        _ => {}
    }
    // Each block's listing ends with a blank line.
    out.push(b'\n');
    Listed {
        id,
        body: std::mem::take(out),
    }
}

/// Whether the two readers agree on this file, and it writes back.
fn compare(tape: &Tzx, bytes: &[u8], listing: &[u8]) -> Result<(), String> {
    let listed = listed_blocks(listing);
    let wanted: Vec<Listed> = tape
        .blocks
        .iter()
        .filter(|block| block.id() != 0x5a)
        .map(expected)
        .collect();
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
    } else if encode(tape) != bytes {
        Err("does not write back byte for byte".to_owned())
    } else {
        Ok(())
    }
}

/// Why this crate refused a file, without the offsets that make each
/// refusal unique.
fn refusal(error: &Error) -> String {
    match error {
        Error::InvalidHeader => "not a TZX header".to_owned(),
        Error::Truncated { .. } => "a block runs past the end of the file".to_owned(),
        other => other.to_string(),
    }
}

/// The block ID libspectrum names when it has no reader for a block.
fn unread_block(stderr: &str) -> Option<u8> {
    let (_, rest) = stderr.split_once("unknown block type 0x")?;
    u8::from_str_radix(rest.get(..2)?, 16).ok()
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
#[ignore = "needs a TZX corpus and Fuse's tzxlist; set FORMAT198X_SPECTRUM_TZX_CORPUS"]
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
                .is_some_and(|ext| ext.eq_ignore_ascii_case("tzx"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .tzx files in {}", corpus.display());

    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let mut ids: BTreeMap<u8, usize> = BTreeMap::new();
    // Read whatever their version, as libspectrum reads them.
    let other_major = &mut 0;
    let mut unexplained = Vec::new();

    for path in &files {
        let bytes = std::fs::read(path).expect("corpus file");
        let ours = decode(&bytes);
        let output = Command::new(&tzxlist)
            // Texts print unconverted only in the C locale.
            .env("LC_ALL", "C")
            .arg(path)
            .output()
            .unwrap_or_else(|e| panic!("run {tzxlist}: {e}"));
        let listing = &output.stdout;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let theirs_ok = output.status.success();

        let outcome = match (&ours, theirs_ok) {
            (Err(error), false) => Ok(format!("both refuse; we say {}", refusal(error))),
            (Err(Error::InvalidHeader), true) if bytes.starts_with(b"PK\x03\x04") => {
                Ok("a ZIP archive named .tzx: libspectrum unpacks it".to_owned())
            }
            (Err(error), true) => Err(format!("only libspectrum reads it; we say {error}")),
            (Ok(tape), false) => match unread_block(&stderr) {
                Some(id) if tape.blocks.iter().any(|block| block.id() == id) => Ok(format!(
                    "a ${id:02X} block, which libspectrum does not read"
                )),
                _ => Err(format!(
                    "only this crate reads it; tzxlist says {}",
                    stderr.trim()
                )),
            },
            (Ok(tape), true) => compare(tape, &bytes, listing).map(|()| "agree".to_owned()),
        };
        match outcome {
            Ok(label) => *outcomes.entry(label).or_default() += 1,
            Err(reason) => {
                *outcomes.entry("unexplained".to_owned()).or_default() += 1;
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                unexplained.push(format!("{} {name}: {reason}", sha256(path)));
            }
        }
        if let Ok(tape) = &ours {
            if tape.version.major != 1 {
                *other_major += 1;
            }
            for block in &tape.blocks {
                *ids.entry(block.id()).or_default() += 1;
            }
        }
    }

    eprintln!("files: {}", files.len());
    for (label, count) in &outcomes {
        eprintln!("{label}: {count}");
    }
    eprintln!("read despite declaring a major version other than 1: {other_major}");
    for (id, count) in &ids {
        eprintln!("blocks with ID ${id:02X}: {count}");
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
