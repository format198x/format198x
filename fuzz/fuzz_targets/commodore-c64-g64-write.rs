#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_g64 as g64;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(g64::parse(rest)) {
            if let Ok(bytes) = tap!(g64::write(&image)) {
                let again = g64::parse(&bytes).expect("re-written G64 parses");
                assert_eq!(again.half_tracks, image.half_tracks);
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let count = match args::len(&mut u, 12) {
        0 => 85 + args::len(&mut u, 300),
        1 => 0,
        _ => args::len(&mut u, 84),
    };
    let mut half_tracks = Vec::new();
    for _ in 0..count {
        half_tracks.push(if args::len(&mut u, 3) == 0 {
            None
        } else {
            let size = match args::len(&mut u, 30) {
                0 => 65_536,
                1 => 0,
                _ => args::len(&mut u, 400),
            };
            Some(g64::G64Track {
                gcr: args::payload(&mut u, size),
                speed_zone: if args::len(&mut u, 9) == 0 {
                    args::num(&mut u)
                } else {
                    args::len(&mut u, 3) as u8
                },
            })
        });
    }
    let image = g64::G64Image {
        version: if args::len(&mut u, 15) == 0 {
            args::num(&mut u)
        } else {
            0
        },
        max_track_length: if args::flag(&mut u) {
            7928
        } else {
            args::num(&mut u)
        },
        half_tracks,
    };
    // `parse` accepts a non-zero version never, no half-tracks never, an empty track never, and
    // a speed zone above 3 only as a different value, so `write` must refuse all four.
    let readable = !image.half_tracks.is_empty()
        && image.version == 0
        && image
            .half_tracks
            .iter()
            .flatten()
            .all(|t| !t.gcr.is_empty() && t.speed_zone <= 3);
    // The two limits the field widths impose.
    let over_limit = image.half_tracks.len() > 84
        || image
            .half_tracks
            .iter()
            .flatten()
            .any(|t| t.gcr.len() > usize::from(u16::MAX));
    let written = tap!(g64::write(&image));
    if !readable {
        assert!(
            written.is_err(),
            "an image parse rejects or changes was written"
        );
        return;
    }
    match written {
        Err(error) => {
            assert!(over_limit, "a writable image was refused: {error}");
            assert!(matches!(
                error,
                g64::G64WriteError::TooManyHalfTracks { .. }
                    | g64::G64WriteError::TrackTooLong { .. }
            ));
        }
        Ok(bytes) => {
            assert!(!over_limit, "an image past a field limit was written");
            let back = g64::parse(&bytes).expect("the crate's own G64 parses");
            let longest = image
                .half_tracks
                .iter()
                .flatten()
                .map(|t| t.gcr.len())
                .max()
                .unwrap_or(0)
                .max(usize::from(image.max_track_length));
            // Documented: the maximum track length is raised to fit the longest track.
            assert_eq!(usize::from(back.max_track_length), longest);
            assert_eq!(back.version, image.version);
            assert_eq!(back.half_tracks, image.half_tracks);
        }
    }
});
