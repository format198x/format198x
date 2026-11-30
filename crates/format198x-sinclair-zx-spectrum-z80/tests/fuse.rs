//! This crate against libspectrum, through Fuse's `snapdump` and `snapconv`,
//! in both directions, for version 1, 2 and 3 snapshots of a 48K, a 128K
//! and a +3, each written compressed and uncompressed:
//!
//! - `snapdump` reads the snapshots this crate writes and reports the
//!   machine, registers, interrupt state, border, paging, AY state and every
//!   RAM page's SHA-1 that this crate wrote;
//! - the `.z80` `snapconv` writes from them decodes here to the same machine
//!   state.
//!
//! Each page mixes noise with the runs the compression treats specially, so
//! a compression mistake shows as a wrong page.
//!
//! `snapconv` writes only version 3, so the second check reads version 3
//! alone. This crate's version 1 and 2 readers have no independent witness.
//!
//! Ignored by default. Set `SNAPDUMP` and `SNAPCONV` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate sinclair-zx-spectrum-z80`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_z80::{Machine, Registers, Version, Z80Snapshot};

/// One 16K page: noise that differs from page to page, with the runs the
/// compression has rules for laid over it.
fn memory(seed: u32) -> Vec<u8> {
    let mut state = seed;
    let mut page: Vec<u8> = (0..16_384)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8
        })
        .collect();
    // A long run of zeros; two `$ED`s, the shortest `$ED` run; a single
    // `$ED` and the five zeros after it, which must not start a run; a run
    // of `$ED`s longer than one count byte holds; four equal bytes, one
    // short of a run.
    page[100..400].fill(0);
    page[1000..1002].fill(0xED);
    page[2000] = 0xED;
    page[2001..2006].fill(0);
    page[3000..3600].fill(0xED);
    page[5000..5004].fill(0x07);
    page
}

/// The `.z80` page numbers a snapshot holds, with the RAM page libspectrum
/// names each one. A 48K's pages 8, 4 and 5 are its `$4000`, `$8000` and
/// `$C000`, which libspectrum calls RAM pages 5, 2 and 0; a 128K's page `n`
/// is RAM page `n - 3`.
fn page_map(machine: Machine) -> Vec<(u8, u8)> {
    match machine {
        Machine::Spectrum48K => vec![(8, 5), (4, 2), (5, 0)],
        _ => (3..11).map(|n| (n, n - 3)).collect(),
    }
}

fn ay() -> [u8; 16] {
    [
        0x12, 0x03, 0x34, 0x05, 0x56, 0x07, 0x1F, 0x38, 0x0F, 0x0E, 0x0D, 0x34, 0x12, 0x0A, 0xFF,
        0x00,
    ]
}

fn registers() -> Registers {
    Registers {
        af: 0xAAAA,
        bc: 0x7777,
        de: 0x6666,
        hl: 0x5555,
        af_alt: 0x4444,
        bc_alt: 0x3333,
        de_alt: 0x2222,
        hl_alt: 0x1111,
        ix: 0x9999,
        iy: 0x8888,
        sp: 0xFF00,
        pc: 0x8123,
        i: 0x3F,
        // Bit 7 set: the format keeps it apart from the other seven.
        r: 0xD5,
        iff1: true,
        iff2: false,
        im: 2,
    }
}

/// The extension after the PC: hardware mode, `$7FFD`, Interface 1 paging,
/// flags, the selected AY register and the AY registers, then zeros out to
/// the version's length, with `$1FFD` last in a +3's.
fn extension(version: Version, mode: u8, port_7ffd: u8, port_1ffd: u8) -> Vec<u8> {
    let mut ext = vec![mode, port_7ffd, 0, 0, 0x0E];
    ext.extend_from_slice(&ay());
    ext.resize(version.extension_len().expect("version 2 or 3") - 2, 0);
    if version == Version::V3Plus3 {
        ext[52] = port_1ffd;
    }
    ext
}

struct Case {
    label: &'static str,
    machine: Machine,
    /// libspectrum's name for the machine.
    name: &'static str,
    snapshot: Z80Snapshot,
}

fn case(label: &'static str, version: Version, mode: u8, machine: Machine) -> Case {
    let (name, port_7ffd, port_1ffd) = match machine {
        Machine::Spectrum48K => ("Spectrum 48K", 0, 0),
        Machine::Spectrum128K => ("Spectrum 128K", 0x1B, 0),
        _ => ("Spectrum +3", 0x1B, 0x04),
    };
    let pages = page_map(machine)
        .into_iter()
        .map(|(number, _)| (number, memory(u32::from(number))))
        .collect();
    let extension = if version == Version::V1 {
        Vec::new()
    } else {
        extension(version, mode, port_7ffd, port_1ffd)
    };
    Case {
        label,
        machine,
        name,
        snapshot: Z80Snapshot {
            version,
            registers: registers(),
            border: 5,
            samrom: false,
            emulator_flags: 0,
            extension,
            pages,
        },
    }
}

fn cases() -> Vec<Case> {
    vec![
        case("v1 48K", Version::V1, 0, Machine::Spectrum48K),
        case("v3 48K", Version::V3, 0, Machine::Spectrum48K),
        case("v2 128K", Version::V2, 3, Machine::Spectrum128K),
        case("v3 128K", Version::V3, 4, Machine::Spectrum128K),
        case("v3 +3", Version::V3Plus3, 7, Machine::SpectrumPlus3),
    ]
}

/// Each RAM page libspectrum should hold, straight from the generated
/// bytes rather than this crate's accessors.
fn expected_ram(machine: Machine) -> Vec<(u8, Vec<u8>)> {
    page_map(machine)
        .into_iter()
        .map(|(number, ram)| (ram, memory(u32::from(number))))
        .collect()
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
            std::env::temp_dir().join(format!("format198x-z80-fuse-{}-{test}", std::process::id()));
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

/// The value `snapdump` prints after `label`.
fn field<'a>(dump: &'a str, label: &str) -> &'a str {
    dump.lines()
        .find_map(|line| line.strip_prefix(label))
        .map(str::trim)
        .unwrap_or_else(|| panic!("no {label:?} in:\n{dump}"))
}

fn hex_list(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
#[ignore = "needs Fuse's snapdump; set SNAPDUMP or put it on PATH"]
fn snapdump_reads_the_snapshots_this_crate_writes() {
    let scratch = Scratch::new("dump");
    for case in cases() {
        for compress in [true, false] {
            let label = format!("{} compress={compress}", case.label);
            let file = scratch.path(&format!("{}-{compress}.z80", case.label.replace(' ', "-")));
            let bytes = case.snapshot.encode(compress).expect("encode");
            std::fs::write(&file, bytes).expect("our snapshot");
            let dump = run("SNAPDUMP", "snapdump", &[text(&file)]);

            assert_eq!(field(&dump, "machine:"), case.name, "{label} machine");
            let r = registers();
            for (name, value) in [
                ("PC:", r.pc),
                ("SP:", r.sp),
                ("AF:", r.af),
                ("AF':", r.af_alt),
                ("BC:", r.bc),
                ("BC':", r.bc_alt),
                ("DE:", r.de),
                ("DE':", r.de_alt),
                ("HL:", r.hl),
                ("HL':", r.hl_alt),
                ("IX:", r.ix),
                ("IY:", r.iy),
            ] {
                assert_eq!(
                    field(&dump, name),
                    format!("0x{value:04X}"),
                    "{label} {name}"
                );
            }
            assert_eq!(field(&dump, "I:"), format!("0x{:02X}", r.i), "{label} I");
            assert_eq!(field(&dump, "R:"), format!("0x{:02X}", r.r), "{label} R");
            assert_eq!(field(&dump, "IFF1:"), "1", "{label} IFF1");
            assert_eq!(field(&dump, "IFF2:"), "0", "{label} IFF2");
            assert_eq!(field(&dump, "IM:"), r.im.to_string(), "{label} IM");
            assert_eq!(field(&dump, "ULA:"), "05", "{label} border");
            if case.machine != Machine::Spectrum48K {
                assert_eq!(field(&dump, "128 mem:"), "0x1B", "{label} $7FFD");
                assert_eq!(field(&dump, "AY:"), "0x0E", "{label} AY register");
                assert_eq!(
                    field(&dump, "AY registers:"),
                    hex_list(&ay()),
                    "{label} AY registers"
                );
            }
            if case.machine == Machine::SpectrumPlus3 {
                assert_eq!(field(&dump, "+3 mem:"), "0x04", "{label} $1FFD");
            }
            for (page, data) in expected_ram(case.machine) {
                let line = format!("ram_page_{page} size: 0x4000, sha1: {}", sha1(&data));
                assert!(
                    dump.contains(&line),
                    "{label}: {line:?} missing from:\n{dump}"
                );
            }
        }
    }
}

#[test]
#[ignore = "needs Fuse's snapconv; set SNAPCONV or put it on PATH"]
fn snapshots_libspectrum_writes_decode_here() {
    let scratch = Scratch::new("convert");
    for case in cases() {
        let stem = case.label.replace(' ', "-");
        let ours = scratch.path(&format!("{stem}-ours.z80"));
        let theirs = scratch.path(&format!("{stem}-theirs.z80"));
        let bytes = case.snapshot.encode(true).expect("encode");
        std::fs::write(&ours, bytes).expect("our snapshot");
        run("SNAPCONV", "snapconv", &[text(&ours), text(&theirs)]);

        let label = case.label;
        let rewritten =
            Z80Snapshot::parse(&std::fs::read(&theirs).expect("libspectrum's snapshot"))
                .expect("parse");
        assert_eq!(rewritten.registers, registers(), "{label} registers");
        assert_eq!(rewritten.border, 5, "{label} border");
        assert_eq!(rewritten.machine(), case.machine, "{label} machine");
        let mut pages = rewritten.pages.clone();
        pages.sort_by_key(|(number, _)| *number);
        let mut expected: Vec<(u8, Vec<u8>)> = page_map(case.machine)
            .into_iter()
            .map(|(number, _)| (number, memory(u32::from(number))))
            .collect();
        expected.sort_by_key(|(number, _)| *number);
        assert_eq!(pages, expected, "{label} memory");
        if case.machine != Machine::Spectrum48K {
            assert_eq!(rewritten.port_7ffd(), Some(0x1B), "{label} $7FFD");
            assert_eq!(rewritten.ay_register(), Some(0x0E), "{label} AY register");
            assert_eq!(rewritten.ay_registers(), Some(ay()), "{label} AY registers");
        }
        if case.machine == Machine::SpectrumPlus3 {
            assert_eq!(rewritten.port_1ffd(), Some(0x04), "{label} $1FFD");
        }
    }
}
