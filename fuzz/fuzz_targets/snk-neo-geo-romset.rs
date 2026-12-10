#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_snk_neo_geo_romset as romset;
    // The crate has no byte-slice reader. File names and contents are the
    // untrusted input, so split the data into up to four files. The first
    // byte picks the split points and a name for each file.
    const NAMES: [&str; 12] = [
        "202-p1.p1",
        "202-s1.s1",
        "202-m1.m1",
        "202-v1.v1",
        "202-v2.v2",
        "202-c1.c1",
        "202-c2.c2",
        "202-p2.p2",
        "202-c3.c3",
        "202-c4.c4",
        "p1.bin",
        "readme.txt",
    ];
    let Some((&seed, rest)) = data.split_first() else {
        return;
    };
    let mut files = Vec::new();
    let mut rest = rest;
    for i in 0..4 {
        let cut = if i == 3 {
            rest.len()
        } else {
            rest.len() / (4 - i)
        };
        let (chunk, tail) = rest.split_at(cut);
        rest = tail;
        let name = NAMES[(usize::from(seed >> (i * 2))
            + usize::from(chunk.first().copied().unwrap_or(0)))
            % NAMES.len()];
        files.push((name.to_owned(), chunk.to_vec()));
    }
    probe!(romset::is_rom_filename(&String::from_utf8_lossy(data)));
    if let Ok(set) = tap!(romset::from_files(files)) {
        probe!(romset::to_files(&set));
    }
});
