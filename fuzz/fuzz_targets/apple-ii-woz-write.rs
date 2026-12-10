#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_apple_ii_woz as woz;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(woz::Woz::parse(rest)) {
            // Documented: encoding preserves the file byte for byte unless track bytes are edited.
            assert_eq!(image.to_bytes(), rest, "to_bytes changed an unedited file");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let info = woz::Info {
        write_protected: args::flag(&mut u),
        synchronized: args::flag(&mut u),
        cleaned: args::flag(&mut u),
        optimal_bit_timing: if args::len(&mut u, 7) == 0 { 0 } else { 32 },
        boot_sector_format: args::num(&mut u),
    };
    let count = if args::len(&mut u, 31) == 0 {
        161
    } else {
        args::len(&mut u, 36)
    };
    let mut tracks = Vec::new();
    for _ in 0..count {
        let bytes = if args::len(&mut u, 15) == 0 {
            40_000
        } else {
            6700
        };
        let mut bits = args::payload(&mut u, bytes);
        if bits.is_empty() {
            bits.push(0xA5);
        }
        // Mostly a bit count that matches the bytes; sometimes not.
        let bit_count = match args::len(&mut u, 15) {
            0 => 0,
            1 => args::num(&mut u),
            _ => (bits.len() * 8 - args::len(&mut u, 7)) as u32,
        };
        tracks.push(woz::Track { bits, bit_count });
    }
    let mut map = [255u8; 160];
    for entry in &mut map {
        match args::len(&mut u, 9) {
            0 => *entry = args::num(&mut u),
            1..=3 if !tracks.is_empty() => *entry = args::len(&mut u, tracks.len() - 1) as u8,
            _ => {}
        }
    }
    let Ok(mut image) = tap!(woz::Woz::from_tracks(info, map, &tracks)) else {
        return;
    };
    assert_eq!(image.info(), info, "info reads back");
    assert_eq!(image.track_map(), &map, "track map reads back");
    for (i, track) in tracks.iter().enumerate() {
        assert_eq!(
            image.track(i),
            Some((&track.bits[..], track.bit_count)),
            "track {i}"
        );
    }
    assert!(image.track(tracks.len()).is_none());
    // Flip write protect and edit a track in place: the encoder must recompute the CRC.
    let protect = args::flag(&mut u);
    image.set_write_protected(protect);
    if let Some(track) = image.track_mut(0) {
        if let Some(first) = track.first_mut() {
            *first ^= 0xFF;
        }
    }
    let bytes = image.to_bytes();
    let again = woz::Woz::parse(&bytes).expect("an edited image re-parses with a fresh CRC");
    assert_eq!(again.info().write_protected, protect);
    for i in 0..tracks.len() {
        assert_eq!(again.track(i), image.track(i), "track {i} after edit");
    }
    assert_eq!(again.to_bytes(), bytes);
});
