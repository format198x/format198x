//! This crate against libspectrum, through Fuse's `snapdump` and `snapconv`,
//! in both directions, for a 48K, a 128K and a +3:
//!
//! - `snapdump` reads the snapshots this crate writes and reports the
//!   machine, registers, interrupt and timing state, border, paging, AY
//!   state and every RAM page's SHA-1 that this crate wrote;
//! - the `.szx` `snapconv` writes from them decodes here to the same machine
//!   state, its zlib-compressed pages inflated by this family's deflate
//!   crate.
//!
//! The pages are written at every compression level and uncompressed, so
//! the family's deflate writer is checked against zlib's reader as well.
//!
//! Ignored by default. Set `SNAPDUMP` and `SNAPCONV` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate sinclair-zx-spectrum-szx`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_szx::deflate::Level;
use format198x_sinclair_zx_spectrum_szx::{
    AyBlock, Chunk, SpectrumRegisters, Szx, Z80Registers, Z80Timing,
};

/// One 16K page: noise that differs from page to page, with repeated
/// stretches laid over it so compression has matches to find.
fn memory(seed: u8) -> Vec<u8> {
    let mut state = u32::from(seed);
    let mut page: Vec<u8> = (0..16_384)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8
        })
        .collect();
    page[100..400].fill(0);
    page.copy_within(1000..1500, 6000);
    page[9000..12_000].fill(seed);
    page
}

fn ay() -> AyBlock {
    AyBlock {
        flags: 0,
        current_register: 0x0E,
        registers: [
            0x12, 0x03, 0x34, 0x05, 0x56, 0x07, 0x1F, 0x38, 0x0F, 0x0E, 0x0D, 0x34, 0x12, 0x0A,
            0xFF, 0x00,
        ],
    }
}

fn registers() -> Z80Registers {
    Z80Registers {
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
        r: 0xD5,
        iff1: true,
        iff2: false,
        im: 2,
        timing: Some(Z80Timing {
            cycles_start: 12_345,
            hold_int_req_cycles: 32,
            // Halted, last instruction not EI.
            flags: 0x02,
            memptr: 0xBEEF,
        }),
    }
}

struct Case {
    label: &'static str,
    /// libspectrum's name for the machine.
    name: &'static str,
    banks: Vec<u8>,
    spectrum: SpectrumRegisters,
    snapshot: Szx,
}

fn case(label: &'static str, machine_id: u8, name: &'static str, banks: Vec<u8>) -> Case {
    let paged = banks.len() > 3;
    let spectrum = SpectrumRegisters {
        border: 5,
        port_7ffd: if paged { 0x1B } else { 0 },
        port_1ffd_or_eff7: if machine_id == 5 { 0x04 } else { 0 },
        port_fe: 0x05,
    };
    let mut snapshot = Szx::new(1, 4, machine_id, 0);
    snapshot
        .chunks
        .push(Chunk::from_z80_registers(&registers()));
    snapshot
        .chunks
        .push(Chunk::from_spectrum_registers(&spectrum));
    if paged {
        snapshot.chunks.push(Chunk::from_ay(&ay()));
    }
    let levels = [
        None,
        Some(Level::NONE),
        Some(Level::FASTEST),
        Some(Level::DEFAULT),
        Some(Level::BEST),
        Some(Level::new(4)),
    ];
    for (i, &bank) in banks.iter().enumerate() {
        let page = memory(bank);
        let chunk = match levels[i % levels.len()] {
            None => Chunk::uncompressed_ram_page(bank, &page),
            Some(level) => Chunk::compressed_ram_page(bank, &page, level),
        };
        snapshot.chunks.push(chunk.expect("16K page"));
    }
    Case {
        label,
        name,
        banks,
        spectrum,
        snapshot,
    }
}

fn cases() -> Vec<Case> {
    vec![
        case("48K", 1, "Spectrum 48K", vec![5, 2, 0]),
        case("128K", 2, "Spectrum 128K", (0..8).collect()),
        case("+3", 5, "Spectrum +3", (0..8).collect()),
    ]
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
            std::env::temp_dir().join(format!("format198x-szx-fuse-{}-{test}", std::process::id()));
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
        let label = case.label;
        let file = scratch.path(&format!("{}.szx", label.replace('+', "plus")));
        std::fs::write(&file, case.snapshot.encode().expect("encode")).expect("our snapshot");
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
            ("meptr:", 0xBEEF),
        ] {
            assert_eq!(
                field(&dump, name),
                format!("0x{value:04X}"),
                "{label} {name}"
            );
        }
        assert_eq!(field(&dump, "I:"), "0x3F", "{label} I");
        assert_eq!(field(&dump, "R:"), "0xD5", "{label} R");
        assert_eq!(field(&dump, "IFF1:"), "1", "{label} IFF1");
        assert_eq!(field(&dump, "IFF2:"), "0", "{label} IFF2");
        assert_eq!(field(&dump, "IM:"), "2", "{label} IM");
        assert_eq!(field(&dump, "halted:"), "1", "{label} halted");
        assert_eq!(
            field(&dump, "last instruction EI:"),
            "0",
            "{label} last instruction EI"
        );
        assert_eq!(field(&dump, "tstates:"), "12345", "{label} T-states");
        assert_eq!(field(&dump, "ULA:"), "05", "{label} border");
        if case.banks.len() > 3 {
            assert_eq!(field(&dump, "128 mem:"), "0x1B", "{label} $7FFD");
            assert_eq!(field(&dump, "AY:"), "0x0E", "{label} AY register");
            assert_eq!(
                field(&dump, "AY registers:"),
                hex_list(&ay().registers),
                "{label} AY registers"
            );
        }
        if case.spectrum.port_1ffd_or_eff7 != 0 {
            assert_eq!(field(&dump, "+3 mem:"), "0x04", "{label} $1FFD");
        }
        for &bank in &case.banks {
            let line = format!(
                "ram_page_{bank} size: 0x4000, sha1: {}",
                sha1(&memory(bank))
            );
            assert!(
                dump.contains(&line),
                "{label}: {line:?} missing from:\n{dump}"
            );
        }
    }
}

#[test]
#[ignore = "needs Fuse's snapconv; set SNAPCONV or put it on PATH"]
fn snapshots_libspectrum_writes_decode_here() {
    let scratch = Scratch::new("convert");
    for case in cases() {
        let label = case.label;
        let stem = label.replace('+', "plus");
        let ours = scratch.path(&format!("{stem}-ours.szx"));
        let theirs = scratch.path(&format!("{stem}-theirs.szx"));
        std::fs::write(&ours, case.snapshot.encode().expect("encode")).expect("our snapshot");
        run("SNAPCONV", "snapconv", &[text(&ours), text(&theirs)]);

        let rewritten =
            Szx::parse(&std::fs::read(&theirs).expect("libspectrum's snapshot")).expect("parse");
        assert_eq!(
            rewritten.machine_id, case.snapshot.machine_id,
            "{label} machine"
        );
        let mut r = rewritten
            .z80_registers()
            .expect("Z80R")
            .expect("a Z80R chunk");
        let timing = r.timing.take().expect("timing");
        let mut want = registers();
        let want_timing = want.timing.take().expect("timing");
        assert_eq!(r, want, "{label} registers");
        assert_eq!(
            (timing.cycles_start, timing.flags, timing.memptr),
            (
                want_timing.cycles_start,
                want_timing.flags,
                want_timing.memptr
            ),
            "{label} timing"
        );
        let s = rewritten
            .spectrum_registers()
            .expect("SPCR")
            .expect("an SPCR chunk");
        assert_eq!(
            (s.border, s.port_7ffd, s.port_1ffd_or_eff7),
            (
                case.spectrum.border,
                case.spectrum.port_7ffd,
                case.spectrum.port_1ffd_or_eff7
            ),
            "{label} border and paging"
        );
        if case.banks.len() > 3 {
            let a = rewritten.ay().expect("AY").expect("an AY chunk");
            assert_eq!(
                (a.current_register, a.registers),
                (0x0E, ay().registers),
                "{label} AY"
            );
        }
        // libspectrum compresses its pages, so this inflates zlib's output.
        assert!(
            rewritten
                .ram_pages()
                .expect("RAMP")
                .iter()
                .all(|p| p.is_compressed()),
            "{label}: libspectrum wrote uncompressed pages"
        );
        let mut pages: Vec<(u8, Vec<u8>)> = rewritten
            .ram_pages()
            .expect("RAMP")
            .iter()
            .map(|p| (p.bank, p.page().expect("page").into_owned()))
            .collect();
        pages.sort_by_key(|(bank, _)| *bank);
        let mut expected: Vec<(u8, Vec<u8>)> = case.banks.iter().map(|&b| (b, memory(b))).collect();
        expected.sort_by_key(|(bank, _)| *bank);
        assert_eq!(pages, expected, "{label} memory");
    }
}
