//! Modules this crate encodes, loaded by two independent players: OpenMPT
//! (`openmpt123`) and xmp. Both must read the title, channel count, order
//! count and pattern count this crate wrote; xmp must also read each
//! sample's name and volume, and which samples hold data.
//!
//! This is one direction only. Neither player writes MOD files, and no
//! independent MOD writer runs in CI, so the other direction rests on real
//! modules instead (see `decisions/commodore-amiga-mod.md`).
//!
//! Ignored by default. Set `OPENMPT123` and `XMP` (or put both on `PATH`),
//! or run `scripts/check-reference.py --crate commodore-amiga-mod`.

use std::path::PathBuf;
use std::process::Command;

use format198x_commodore_amiga_mod::{Module, Note, Sample, encode};

/// `(magic, title, song length, orders played, stored patterns)`.
type Shape = (&'static [u8; 4], &'static str, u8, &'static [u8], usize);

const SHAPES: [Shape; 4] = [
    (b"M.K.", "one pattern", 1, &[0], 1),
    (b"M!K!", "three in order", 3, &[0, 1, 2], 3),
    (b"FLT4", "repeats", 6, &[0, 1, 0, 2, 1, 0], 3),
    (b"4CHN", "long song", 40, &[0, 1, 2, 3], 4),
];

fn module(magic: [u8; 4], title: &str, song_length: u8, played: &[u8], stored: usize) -> Module {
    let mut title_bytes = [0u8; 20];
    title_bytes[..title.len()].copy_from_slice(title.as_bytes());
    let samples = core::array::from_fn(|i| {
        let mut name_bytes = [0u8; 22];
        let name = format!("sample {i:02}");
        name_bytes[..name.len()].copy_from_slice(name.as_bytes());
        // Every third sample is empty; the rest vary in length, volume and
        // loop.
        let len = if i % 3 == 2 { 0 } else { 64 + i * 50 };
        Sample {
            name_bytes,
            data: (0..len).map(|b| (b * 13 + i) as u8).collect(),
            volume: (i * 2) as u8,
            finetune_byte: 0,
            repeat_start_words: if i % 2 == 0 { 0 } else { 8 },
            repeat_length_words: if i % 2 == 0 { 1 } else { 16 },
        }
    });
    let patterns = (0..stored)
        .map(|p| {
            let mut pattern = [[Note::default(); 4]; 64];
            for (row, cells) in pattern.iter_mut().enumerate().step_by(4) {
                cells[row / 4 % 4] = Note {
                    sample: (1 + (p + row) % 30) as u8,
                    period: [856, 428, 214, 113][row % 4],
                    effect: 0x0C,
                    param: 0x40,
                };
            }
            pattern
        })
        .collect();
    let mut order_table = [0u8; 128];
    for (slot, entry) in order_table
        .iter_mut()
        .take(usize::from(song_length))
        .enumerate()
    {
        *entry = played[slot % played.len()];
    }
    Module {
        title_bytes,
        samples,
        song_length,
        order_table,
        restart: 127,
        magic,
        patterns,
        trailing: Vec::new(),
    }
}

fn tool(variable: &str, default: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| default.to_owned())
}

fn run(program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("run {program}: {e}"));
    assert!(
        output.status.success(),
        "{program} {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr)
}

/// The value after `label` on the first line that starts with it.
fn field<'a>(report: &'a str, label: &str) -> &'a str {
    report
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(label))
        .map(|rest| rest.trim_start_matches(['.', ':', ' ']).trim())
        .unwrap_or_else(|| panic!("no {label:?} in:\n{report}"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "format198x-mod-players-{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

#[test]
#[ignore = "needs openmpt123 and xmp; set OPENMPT123 and XMP or put them on PATH"]
fn modules_this_crate_writes_load_in_openmpt_and_xmp() {
    let dir = scratch("load");
    for (magic, title, song_length, played, stored) in SHAPES {
        let module = module(*magic, title, song_length, played, stored);
        let path = dir.join(format!("{}.mod", title.replace(' ', "-")));
        std::fs::write(&path, encode(&module).expect("encode")).expect("write module");
        let file = path.to_str().expect("UTF-8 path");
        let label = String::from_utf8_lossy(magic).into_owned();

        let openmpt = run(&tool("OPENMPT123", "openmpt123"), &["--info", file]);
        assert!(
            field(&openmpt, "Type").starts_with("mod"),
            "{label}: {openmpt}"
        );
        assert_eq!(field(&openmpt, "Title"), title, "{label}");
        assert_eq!(field(&openmpt, "Channels"), "4", "{label}");
        assert_eq!(
            field(&openmpt, "Orders"),
            song_length.to_string(),
            "{label}"
        );
        assert_eq!(field(&openmpt, "Patterns"), stored.to_string(), "{label}");
        assert_eq!(field(&openmpt, "Samples"), "31", "{label}");

        let xmp = run(&tool("XMP", "xmp"), &["--load-only", "-v", "-v", file]);
        assert_eq!(field(&xmp, "Module name"), title, "{label}");
        assert_eq!(
            field(&xmp, "Module length"),
            format!("{song_length} patterns"),
            "{label}"
        );
        assert_eq!(field(&xmp, "Patterns"), stored.to_string(), "{label}");
        assert_eq!(field(&xmp, "Samples"), "31", "{label}");
        for (i, sample) in module.samples.iter().enumerate() {
            let row = xmp
                .lines()
                .find(|line| line.starts_with(&format!("{:02x} ", i + 1)))
                .unwrap_or_else(|| panic!("{label}: no instrument {} in:\n{xmp}", i + 1));
            assert!(
                row[3..].starts_with(&sample.name()),
                "{label}: instrument {}: {row}",
                i + 1
            );
            // Vl Fade Env Ns [Sub] Gv Vl Fine ...: the first volume is xmp's
            // instrument volume, always 0x40; the sample's own is the second,
            // and only a sample with data has one.
            let columns: Vec<&str> = row[36..].split_whitespace().collect();
            let has_data = if sample.data.is_empty() { "00" } else { "01" };
            assert_eq!(
                columns[3],
                has_data,
                "{label}: sample data {}: {row}",
                i + 1
            );
            if !sample.data.is_empty() {
                assert_eq!(
                    columns[6],
                    format!("{:02x}", sample.volume),
                    "{label}: volume {}: {row}",
                    i + 1
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
