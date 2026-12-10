#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_atari_st_msa as msa;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(msa::parse(rest)) {
            // A parsed archive may start past track 0; the writer always starts there, and the
            // tracks before the first are zero-filled in `data`, so only the data must agree.
            if let Ok(bytes) = tap!(msa::write(
                image.sectors_per_track,
                image.sides,
                &image.data
            )) {
                let again = msa::parse(&bytes).expect("re-written MSA parses");
                assert_eq!(again.data, image.data);
                assert_eq!(again.sectors_per_track, image.sectors_per_track);
                assert_eq!(again.sides, image.sides);
                assert_eq!(again.last_track, image.last_track);
                assert_eq!(again.first_track, 0);
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let spt = match args::len(&mut u, 5) {
        0 => args::len(&mut u, 70),
        n => [9, 10, 11, 18, 9][n % 5],
    };
    let sides = args::len(&mut u, 3);
    let tracks = match args::len(&mut u, 6) {
        0 => 257,
        1 => 0,
        n => n * 11,
    };
    let cylinder = spt * 512 * sides;
    let mut len = cylinder * tracks;
    match args::len(&mut u, 6) {
        0 => len += 1,
        1 => len = len.saturating_sub(1),
        _ => {}
    }
    // Bound the work: a 256-track, 64-sector, 2-side disk would be 16 MiB.
    if len > 2_100_000 {
        len = 2_100_000;
    }
    let mut disk = args::payload(&mut u, len);
    disk.resize(len, 0xE5);
    if let Ok(bytes) = tap!(msa::write(spt, sides, &disk)) {
        let image = msa::parse(&bytes).expect("the crate's own MSA parses");
        assert_eq!(image.sectors_per_track, spt);
        assert_eq!(image.sides, sides);
        assert_eq!(image.first_track, 0);
        assert_eq!(image.tracks(), len / cylinder);
        assert_eq!(image.data, disk, "disk contents read back");
    }
});
