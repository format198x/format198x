//! This crate against libspectrum, through Fuse's `rzxdump`, `rzxtool` and
//! `snapdump`, in both directions:
//!
//! - `rzxdump` reads the uncompressed recordings this crate writes and
//!   reports the header, creator, snapshot and input blocks and every
//!   frame's instruction count, `IN` count and repeat marker;
//! - `rzxtool` inflates the compressed recordings this crate writes and
//!   rewrites them uncompressed: the frames it writes back are ours, and the
//!   snapshot it extracts holds our registers and memory, which `snapdump`
//!   reports;
//! - the compressed recordings `rzxtool` writes decode here: the frames
//!   inflate to ours, and the embedded snapshot inflates to the bytes
//!   `rzxtool` extracts from it.
//!
//! `rzxdump` does not print the `IN` bytes themselves, and `rzxtool`
//! replaces the creator block and re-encodes the snapshot, so those are
//! checked through the round trips instead.
//!
//! Ignored by default. Set `RZXDUMP`, `RZXTOOL` and `SNAPDUMP` (or put them
//! on `PATH`), or run `scripts/check-reference.py --crate
//! sinclair-zx-spectrum-rzx`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_sinclair_zx_spectrum_rzx::deflate::Level;
use format198x_sinclair_zx_spectrum_rzx::{Block, Creator, Frame, InputBlock, Rzx, SnapshotBlock};

/// Bytes that differ from place to place, so memory read from the wrong
/// place shows.
fn noise(seed: u32, len: usize) -> Vec<u8> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8
        })
        .collect()
}

/// The 48K of RAM the snapshot holds, `$4000` upwards.
fn ram() -> Vec<u8> {
    let mut ram = noise(48, 49_152);
    // A compressible stretch, so the deflate streams carry matches.
    ram[0x1000..0x3000].fill(0);
    ram
}

/// An uncompressed version 1 `.z80`: the 30-byte header, PC `$8123`, SP
/// `$FF00`, border 2, interrupt mode 1, then the 48K as stored.
fn z80() -> Vec<u8> {
    let mut header = [0u8; 30];
    header[6..8].copy_from_slice(&0x8123u16.to_le_bytes());
    header[8..10].copy_from_slice(&0xFF00u16.to_le_bytes());
    header[12] = 2 << 1;
    header[29] = 1;
    [header.to_vec(), ram()].concat()
}

/// Frames with inputs of different lengths, none at all, and runs that
/// repeat the previous frame's inputs.
fn frames() -> Vec<Frame> {
    let inputs: [&[u8]; 8] = [
        &[0xBF, 0xFF, 0x1F],
        &[0xBF, 0xFF, 0x1F],
        &[0xFE],
        &[],
        &[0x7F; 40],
        &[0x7F; 40],
        &[0x7F; 40],
        &[0x01, 0x02],
    ];
    inputs
        .iter()
        .enumerate()
        .map(|(n, inputs)| Frame {
            fetch_count: 17_000 + 3 * n as u16,
            inputs: inputs.to_vec(),
        })
        .collect()
}

/// Whether each frame's inputs repeat the previous frame's, as a writer
/// marks them.
fn repeats() -> Vec<bool> {
    let frames = frames();
    (0..frames.len())
        .map(|n| n > 0 && frames[n].inputs == frames[n - 1].inputs)
        .collect()
}

fn creator() -> Creator {
    let mut name = [0u8; 20];
    name[..9].copy_from_slice(b"format198");
    Creator {
        name,
        version_major: 3,
        version_minor: 7,
        custom: vec![1, 2, 3],
    }
}

fn recording(compress: bool) -> Rzx {
    let (snapshot, input) = if compress {
        (
            SnapshotBlock::compressed(*b"z80\0", &z80(), Level::BEST),
            InputBlock::from_frames_compressed(4_321, &frames(), Level::DEFAULT),
        )
    } else {
        (
            SnapshotBlock::embedded(*b"z80\0", z80()),
            InputBlock::from_frames(4_321, &frames()),
        )
    };
    Rzx {
        major: 0,
        minor: 13,
        flags: 0,
        blocks: vec![
            Block::Creator(creator()),
            Block::Snapshot(snapshot.expect("snapshot block")),
            Block::Input(input.expect("input block")),
        ],
    }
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
            std::env::temp_dir().join(format!("format198x-rzx-fuse-{}-{test}", std::process::id()));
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

/// The value `rzxdump` or `snapdump` prints after `label`.
fn field<'a>(dump: &'a str, label: &str) -> &'a str {
    dump.lines()
        .find_map(|line| line.trim_start().strip_prefix(label))
        .map(str::trim)
        .unwrap_or_else(|| panic!("no {label:?} in:\n{dump}"))
}

fn input_block(rzx: &Rzx) -> &InputBlock {
    rzx.blocks
        .iter()
        .find_map(|block| match block {
            Block::Input(input) => Some(input),
            _ => None,
        })
        .expect("an input block")
}

fn snapshot_block(rzx: &Rzx) -> &SnapshotBlock {
    rzx.blocks
        .iter()
        .find_map(|block| match block {
            Block::Snapshot(snapshot) => Some(snapshot),
            _ => None,
        })
        .expect("a snapshot block")
}

#[test]
#[ignore = "needs Fuse's rzxdump; set RZXDUMP or put it on PATH"]
fn rzxdump_reads_the_recordings_this_crate_writes() {
    let scratch = Scratch::new("dump");
    let file = scratch.path("ours.rzx");
    std::fs::write(&file, recording(false).encode().expect("encode")).expect("our recording");
    let dump = run("RZXDUMP", "rzxdump", &[text(&file)]);

    assert_eq!(field(&dump, "Major version:"), "0");
    assert_eq!(field(&dump, "Minor version:"), "13");
    assert_eq!(field(&dump, "Creator:"), "`format198'");
    assert_eq!(field(&dump, "Creator major version:"), "3");
    assert_eq!(field(&dump, "Creator minor version:"), "7");
    assert_eq!(field(&dump, "Creator custom data:"), "3 bytes");
    assert_eq!(field(&dump, "Snapshot extension:"), "`z80'");
    assert_eq!(
        field(&dump, "Snap length:"),
        format!("{} bytes", z80().len())
    );
    assert_eq!(field(&dump, "Frame count:"), frames().len().to_string());
    assert_eq!(field(&dump, "Tstate counter:"), "4321");

    let reported: Vec<(String, String)> = dump
        .split("Examining frame ")
        .skip(1)
        .map(|frame| {
            (
                field(frame, "Instruction count:").to_owned(),
                frame
                    .lines()
                    .nth(2)
                    .map(str::trim)
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect();
    let expected: Vec<(String, String)> = frames()
        .iter()
        .zip(repeats())
        .map(|(frame, repeat)| {
            (
                frame.fetch_count.to_string(),
                if repeat {
                    "(Repeat last frame's INs)".to_owned()
                } else {
                    format!("IN count: {}", frame.inputs.len())
                },
            )
        })
        .collect();
    assert_eq!(reported, expected, "frames");
}

#[test]
#[ignore = "needs Fuse's rzxtool and snapdump; set RZXTOOL and SNAPDUMP or put them on PATH"]
fn libspectrum_inflates_the_compressed_recordings_this_crate_writes() {
    let scratch = Scratch::new("inflate");
    let ours = scratch.path("ours.rzx");
    let plain = scratch.path("plain.rzx");
    let snapshot = scratch.path("snapshot.z80");
    let rzx = recording(true);
    assert!(input_block(&rzx).is_compressed() && snapshot_block(&rzx).is_compressed());
    std::fs::write(&ours, rzx.encode().expect("encode")).expect("our recording");

    run("RZXTOOL", "rzxtool", &["-u", text(&ours), text(&plain)]);
    let rewritten =
        Rzx::parse(&std::fs::read(&plain).expect("libspectrum's recording")).expect("parse");
    let input = input_block(&rewritten);
    assert!(
        !input.is_compressed(),
        "rzxtool -u wrote a compressed stream"
    );
    assert_eq!(input.tstate_counter, 4_321, "T-state counter");
    assert_eq!(input.frames().expect("frames"), frames(), "frames");

    let extract = format!("0,{}", text(&snapshot));
    run("RZXTOOL", "rzxtool", &["-e", &extract, text(&ours)]);
    let dump = run("SNAPDUMP", "snapdump", &[text(&snapshot)]);
    assert_eq!(field(&dump, "PC:"), "0x8123", "PC");
    assert_eq!(field(&dump, "SP:"), "0xFF00", "SP");
    assert_eq!(field(&dump, "IM:"), "1", "IM");
    assert_eq!(field(&dump, "ULA:"), "02", "border");
    for (page, block) in [5, 2, 0].iter().zip(ram().chunks(16_384)) {
        let line = format!("ram_page_{page} size: 0x4000, sha1: {}", sha1(block));
        assert!(dump.contains(&line), "{line:?} missing from:\n{dump}");
    }
}

#[test]
#[ignore = "needs Fuse's rzxtool; set RZXTOOL or put it on PATH"]
fn recordings_libspectrum_writes_decode_here() {
    let scratch = Scratch::new("convert");
    let ours = scratch.path("ours.rzx");
    let theirs = scratch.path("theirs.rzx");
    let snapshot = scratch.path("snapshot.z80");
    std::fs::write(&ours, recording(false).encode().expect("encode")).expect("our recording");

    run(
        "RZXTOOL",
        "rzxtool",
        // `rzxtool` writes an output file only for an operation; deleting a
        // block that does not exist changes nothing and writes the
        // recording back, compressed.
        &["-d", "99", text(&ours), text(&theirs)],
    );
    let rewritten =
        Rzx::parse(&std::fs::read(&theirs).expect("libspectrum's recording")).expect("parse");
    let input = input_block(&rewritten);
    assert!(
        input.is_compressed(),
        "rzxtool wrote an uncompressed stream"
    );
    assert_eq!(input.tstate_counter, 4_321, "T-state counter");
    assert_eq!(input.frames().expect("frames"), frames(), "frames");

    let block = snapshot_block(&rewritten);
    assert!(
        block.is_compressed(),
        "rzxtool wrote an uncompressed snapshot"
    );
    let extract = format!("0,{}", text(&snapshot));
    run("RZXTOOL", "rzxtool", &["-e", &extract, text(&theirs)]);
    assert_eq!(
        block.snapshot().expect("inflate").as_ref(),
        std::fs::read(&snapshot).expect("extracted snapshot"),
        "snapshot"
    );
}
