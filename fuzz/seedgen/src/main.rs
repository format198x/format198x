//! Writes deterministic, synthetic seed inputs for the fuzz targets into
//! `fuzz/seeds/<target>/`. Every seed is checked against the target's own
//! reader and the run fails if one is rejected.

mod c64;
mod disks;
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
    c64::all(&mut seeds);
    misc::all(&mut seeds);
    spectrum::all(&mut seeds);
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
