//! Writes deterministic, synthetic seed inputs for the fuzz targets into
//! `fuzz/seeds/<target>/`. Every seed is checked against the target's own
//! reader and the run fails if one is rejected.

mod c64;
mod disks;
mod faults;
#[path = "../../../crates/format198x-lha/tests/support/mod.rs"]
mod lha;
mod misc;
mod spectrum;

use std::fs;
use std::path::PathBuf;

/// Collects seeds for one target at a time and writes them out.
pub struct Seeds {
    root: PathBuf,
    pub total: usize,
    pub count: usize,
}

impl Seeds {
    /// Write `items` under `target`, requiring `reader` to accept every one.
    pub fn target<F>(&mut self, target: &str, reader: F, items: Vec<(&str, Vec<u8>)>)
    where
        F: Fn(&[u8]) -> bool,
    {
        let dir = self.root.join(target);
        fs::create_dir_all(&dir).expect("create seed dir");
        assert!(!items.is_empty(), "{target}: no seeds");
        for (name, bytes) in items {
            assert!(
                reader(&bytes),
                "{target}/{name}: the reader rejected this seed"
            );
            fs::write(dir.join(name), &bytes).expect("write seed");
            self.total += bytes.len();
            self.count += 1;
        }
    }

    /// Give each `<target>-write` target that has a reparse mode a copy of the
    /// reader target's seeds. Its first byte selects the mode, and a low three
    /// bits of zero mean "parse these bytes and write them back", so each copy
    /// gets a leading zero. The seeds were already checked against the reader.
    fn reparse_copies(&mut self) {
        let targets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fuzz_targets");
        let mut dirs: Vec<_> = fs::read_dir(&self.root)
            .expect("read seed dir")
            .map(|e| e.expect("seed dir entry").path())
            .collect();
        dirs.sort();
        for dir in dirs {
            let name = dir
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            let Ok(source) = fs::read_to_string(targets.join(format!("{name}-write.rs"))) else {
                continue;
            };
            if !source.contains("args::split") {
                continue;
            }
            let out = self.root.join(format!("{name}-write"));
            fs::create_dir_all(&out).expect("create seed dir");
            for entry in fs::read_dir(&dir).expect("read seeds") {
                let path = entry.expect("seed entry").path();
                let mut bytes = vec![0u8];
                bytes.extend(fs::read(&path).expect("read seed"));
                fs::write(out.join(path.file_name().expect("seed name")), &bytes)
                    .expect("write seed");
                self.total += bytes.len();
                self.count += 1;
            }
        }
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../seeds");
    let _ = fs::remove_dir_all(&root);
    let mut seeds = Seeds {
        root,
        total: 0,
        count: 0,
    };
    disks::all(&mut seeds);
    faults::all(&mut seeds);
    c64::all(&mut seeds);
    misc::all(&mut seeds);
    spectrum::all(&mut seeds);
    seeds.reparse_copies();
    println!("{} seeds, {} bytes", seeds.count, seeds.total);
}

/// Deterministic filler so seeds are reproducible and not all zeros.
pub fn noise(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect()
}

/// Filler with long runs, so run-length coders have something to chew on.
pub fn runs(len: usize, seed: u64) -> Vec<u8> {
    let n = noise(len, seed);
    (0..len)
        .map(|i| if (i / 37) % 3 == 0 { n[i] } else { 0xE5 })
        .collect()
}
