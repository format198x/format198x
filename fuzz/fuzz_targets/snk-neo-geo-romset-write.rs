#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_snk_neo_geo_romset as neo;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    let mut u = Unstructured::new(rest);
    if reparse {
        // Arbitrary file names around arbitrary contents.
        let mut files = Vec::new();
        for _ in 0..args::len(&mut u, 8) {
            let name = args::name_from(&mut u, 14, b"pPsSmMvVcC0123456789.-_/\\ abz");
            let size = args::len(&mut u, 40);
            files.push((name, args::payload(&mut u, size)));
        }
        for (name, _) in &files {
            probe!(neo::is_rom_filename(name));
        }
        if let Ok(set) = tap!(neo::from_files(files)) {
            probe!(neo::to_files(&set));
        }
        return;
    }
    let big_p = args::len(&mut u, 60) == 0;
    let p_len = if big_p {
        0x200000
    } else {
        args::len(&mut u, 300)
    };
    let mut p = args::payload(&mut u, p_len);
    p.resize(p_len, 0);
    // A 2 MiB P region sometimes carries the Neo Geo header in its upper half.
    if big_p && args::flag(&mut u) {
        p[0x100000 + 0x100..0x100000 + 0x108].copy_from_slice(b"NEO-GEO\0");
        p[0x100000 + 0x108..0x100000 + 0x10a].copy_from_slice(&[1, 0]);
        p[0x100000 + 0x10a..0x100000 + 0x10e].copy_from_slice(&0x200000u32.to_be_bytes());
    }
    let c_len = args::len(&mut u, 100);
    let mut c = args::payload(&mut u, c_len);
    c.resize(c_len, 0);
    let set = neo::RomSet {
        p,
        s: args::payload(&mut u, 100),
        m: args::payload(&mut u, 100),
        v_a: args::payload(&mut u, 100),
        v_b: args::payload(&mut u, 100),
        c,
    };
    match tap!(neo::to_files(&set)) {
        Ok(files) => {
            // Documented (to_files): reading the returned files preserves every region byte.
            match neo::from_files(files.clone()) {
                Ok(back) => assert_eq!(
                    back,
                    set,
                    "regions read back; files: {:?}",
                    files.iter().map(|f| (&f.0, f.1.len())).collect::<Vec<_>>()
                ),
                Err(e) => panic!("the crate wrote a set its own reader rejects: {e}"),
            }
        }
        Err(_) => assert!(set.p.is_empty() || set.c.len() % 2 == 1),
    }
});
