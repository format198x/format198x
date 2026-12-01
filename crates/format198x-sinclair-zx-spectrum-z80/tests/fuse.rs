//! This crate against libspectrum, through Fuse's `snapdump` and `snapconv`,
//! in both directions, for version 1, 2 and 3 snapshots of a 48K, a 128K
//! and a +3, each written compressed and uncompressed:
//!
//! - `snapdump` reads the snapshots this crate writes and reports the
//!   machine, registers, interrupt state, border, paging, AY state and every
//!   RAM page's SHA-1 that this crate wrote;
//! - this crate, reading those same bytes, reports what `snapdump` reports;
//! - the `.z80` `snapconv` writes from them decodes here to the same machine
//!   state;
//! - for every hardware mode in version 2 and 3 headers, with byte 37's
//!   "modify hardware" bit clear and set, this crate names the machine and
//!   interface libspectrum loads, or both refuse the mode.
//!
//! Each page mixes noise with the runs the compression treats specially, so
//! a compression mistake shows as a wrong page.
//!
//! `snapconv` writes only version 3, so libspectrum never writes the
//! version 1 and 2 files read here. Their reader is witnessed instead by
//! reading the same bytes as libspectrum and agreeing with it field by
//! field. Where the two cannot be compared:
//!
//! - libspectrum loads a SamRam as a plain 48K, so it cannot tell mode 2
//!   from mode 0;
//! - libspectrum has no Didaktik Kompakt and refuses mode 11;
//! - libspectrum ignores the rule that a byte 12 of `$FF` reads as 1, so no
//!   header here uses it.
//!
//! Ignored by default. Set `SNAPDUMP` and `SNAPCONV` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate sinclair-zx-spectrum-z80`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_z80::{Interface, Machine, Registers, Version, Z80Snapshot};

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
            slt: None,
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

/// Run a tool, returning whether it succeeded and what it printed.
fn try_run(variable: &str, default: &str, args: &[&str]) -> (bool, String) {
    let tool = std::env::var(variable).unwrap_or_else(|_| default.to_owned());
    let output = Command::new(&tool)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("run {tool}: {e}"));
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    (output.status.success(), text)
}

fn run(variable: &str, default: &str, args: &[&str]) -> String {
    let (ok, text) = try_run(variable, default, args);
    assert!(ok, "{variable} {args:?} failed:\n{text}");
    text
}

/// How libspectrum reports a machine and interface this crate names: the
/// machine name `snapdump` prints, and whether it marks Interface 1 or an
/// M.G.T. interface active. `None` for a machine libspectrum does not have.
fn libspectrum_view(
    machine: Machine,
    interface: Option<Interface>,
) -> Option<(&'static str, bool, bool)> {
    let name = match machine {
        Machine::Spectrum16K => "Spectrum 16K",
        Machine::Spectrum48K | Machine::SamRam => "Spectrum 48K",
        Machine::Spectrum128K => "Spectrum 128K",
        Machine::SpectrumPlus2 => "Spectrum +2",
        Machine::SpectrumPlus2A => "Spectrum +2A",
        Machine::SpectrumPlus3 => "Spectrum +3",
        Machine::Pentagon128 => "Pentagon 128K",
        Machine::Scorpion256 => "Scorpion ZS 256",
        Machine::Tc2048 => "Timex TC2048",
        Machine::Tc2068 => "Timex TC2068",
        Machine::Ts2068 => "Timex TS2068",
        _ => return None,
    };
    Some((
        name,
        interface == Some(Interface::Interface1),
        interface == Some(Interface::Mgt),
    ))
}

/// The machine `snapdump` reports, as [`libspectrum_view`] describes it.
/// The M.G.T. interface shows as a +D, the one libspectrum loads.
fn dumped_machine(dump: &str) -> (&str, bool, bool) {
    (
        field(dump, "machine:"),
        dump.contains("\nINTERFACE I\n"),
        dump.contains("\n+D\n"),
    )
}

/// Assert that this crate, reading a file, reports what `snapdump` reports
/// for it: machine, registers, interrupt state, border, paging, AY state
/// and every RAM page.
fn assert_reads_alike(dump: &str, snap: &Z80Snapshot, label: &str) {
    let machine = snap.machine();
    let interface = snap.interface();
    let view = libspectrum_view(machine, interface)
        .unwrap_or_else(|| panic!("{label}: libspectrum has no {machine:?}"));
    assert_eq!(
        dumped_machine(dump),
        view,
        "{label}: our {machine:?} with {interface:?}"
    );
    let r = snap.registers;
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
            field(dump, name),
            format!("0x{value:04X}"),
            "{label}: our {name}"
        );
    }
    assert_eq!(
        field(dump, "I:"),
        format!("0x{:02X}", r.i),
        "{label}: our I"
    );
    assert_eq!(
        field(dump, "R:"),
        format!("0x{:02X}", r.r),
        "{label}: our R"
    );
    assert_eq!(
        field(dump, "IFF1:"),
        u8::from(r.iff1).to_string(),
        "{label}: our IFF1"
    );
    assert_eq!(
        field(dump, "IFF2:"),
        u8::from(r.iff2).to_string(),
        "{label}: our IFF2"
    );
    assert_eq!(field(dump, "IM:"), r.im.to_string(), "{label}: our IM");
    assert_eq!(
        field(dump, "ULA:"),
        format!("{:02X}", snap.border),
        "{label}: our border"
    );
    if !matches!(view.0, "Spectrum 16K" | "Spectrum 48K") {
        let port = snap.port_7ffd().expect("a 128K header");
        assert_eq!(
            field(dump, "128 mem:"),
            format!("0x{port:02X}"),
            "{label}: our $7FFD"
        );
        let ay = snap.ay_register().expect("a 128K header");
        assert_eq!(
            field(dump, "AY:"),
            format!("0x{ay:02X}"),
            "{label}: our AY register"
        );
        let regs = snap.ay_registers().expect("a 128K header");
        assert_eq!(
            field(dump, "AY registers:"),
            hex_list(&regs),
            "{label}: our AY registers"
        );
    }
    if machine == Machine::SpectrumPlus3 {
        let port = snap.port_1ffd().expect("a 55-byte extension");
        assert_eq!(
            field(dump, "+3 mem:"),
            format!("0x{port:02X}"),
            "{label}: our $1FFD"
        );
    }
    let map = page_map(machine);
    assert_eq!(snap.pages.len(), map.len(), "{label}: our page count");
    for (number, data) in &snap.pages {
        let ram = map
            .iter()
            .find(|(n, _)| n == number)
            .map(|(_, ram)| *ram)
            .unwrap_or_else(|| panic!("{label}: our page {number} is not in {machine:?}"));
        let line = format!("ram_page_{ram} size: 0x4000, sha1: {}", sha1(data));
        assert!(
            dump.contains(&line),
            "{label}: our page {number}, {line:?}, missing from:\n{dump}"
        );
    }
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
            std::fs::write(&file, &bytes).expect("our snapshot");
            let dump = run("SNAPDUMP", "snapdump", &[text(&file)]);
            let read_back = Z80Snapshot::parse(&bytes).expect("parse");
            assert_reads_alike(&dump, &read_back, &label);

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

#[test]
#[ignore = "needs Fuse's snapdump; set SNAPDUMP or put it on PATH"]
fn every_hardware_mode_names_the_machine_libspectrum_loads() {
    let scratch = Scratch::new("modes");
    let modes = (0..=16).chain([127, 128, 129, 255]);
    for version in [Version::V2, Version::V3] {
        // Byte 37 clear, then with "modify hardware" set.
        for flags in [0x00, 0x80] {
            for mode in modes.clone() {
                let label = format!("{version:?} mode {mode} byte 37 {flags:#04X}");
                let mut extension = extension(version, mode, 0x1B, 0);
                extension[3] = flags;
                if version == Version::V3 {
                    // An M.G.T. interface of type 16, a +D, which
                    // libspectrum marks active; other modes ignore the byte.
                    extension[49] = 16;
                }
                let snapshot = Z80Snapshot {
                    version,
                    registers: registers(),
                    border: 5,
                    samrom: false,
                    emulator_flags: 0,
                    extension,
                    pages: Vec::new(),
                    slt: None,
                };
                let file = scratch.path(&format!("{version:?}-{flags}-{mode}.z80"));
                let bytes = snapshot.encode(false).expect("encode");
                std::fs::write(&file, &bytes).expect("our snapshot");
                let (loaded, dump) = try_run("SNAPDUMP", "snapdump", &[text(&file)]);
                let read = Z80Snapshot::parse(&bytes).expect("parse");
                let (machine, interface) = (read.machine(), read.interface());
                match libspectrum_view(machine, interface) {
                    Some(view) => {
                        assert!(
                            loaded,
                            "{label}: we read {machine:?} with {interface:?}, libspectrum refused:\n{dump}"
                        );
                        assert_eq!(
                            dumped_machine(&dump),
                            view,
                            "{label}: we read {machine:?} with {interface:?}"
                        );
                    }
                    None => assert!(
                        !loaded,
                        "{label}: we read {machine:?}, libspectrum loaded {:?}",
                        dumped_machine(&dump)
                    ),
                }
            }
        }
    }
}
