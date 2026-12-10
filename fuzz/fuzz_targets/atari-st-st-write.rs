#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_atari_st_st as st;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(st::parse(rest)) {
            let bytes = image.to_bytes().expect("a parsed image re-serialises");
            assert_eq!(
                bytes,
                rest[..bytes.len()],
                "to_bytes writes the file back unchanged"
            );
            assert_eq!(st::parse(&bytes), Ok(image));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // A geometry whose arithmetic overflows must be an error, not a panic.
    if args::flag(&mut u) {
        let geometry = st::Geometry {
            tracks: args::num(&mut u),
            sides: args::num(&mut u),
            sectors_per_track: args::num(&mut u),
        };
        // Documented (Geometry::size): the arithmetic saturates at usize::MAX, so a huge
        // geometry is a size that no data matches, not a panic.
        probe!(geometry.size());
        let image = st::StImage {
            geometry,
            data: args::payload(&mut u, 2000),
            trailing: args::payload(&mut u, 20),
        };
        probe!(image.to_bytes());
        return;
    }
    let geometry = st::Geometry {
        tracks: args::len(&mut u, 90),
        sides: args::len(&mut u, 3),
        sectors_per_track: args::len(&mut u, 13),
    };
    let blank = st::blank(geometry);
    assert_eq!(blank.data.len(), geometry.size());
    assert!(blank.trailing.is_empty());
    let bytes = blank.to_bytes().expect("a blank image serialises");
    assert_eq!(bytes.len(), geometry.size());
    if let Ok(parsed) = tap!(st::parse(&bytes)) {
        // A blank image has no boot sector geometry, so the size alone must find the same
        // number of sectors, though it may choose a different tracks/sides split.
        assert_eq!(parsed.geometry.size(), geometry.size());
        assert_eq!(parsed.data, blank.data);
    }
    // A hand-built image with a boot sector BPB and trailing bytes.
    let mut image = blank;
    let fill = args::payload(&mut u, 64);
    let n = fill.len().min(image.data.len());
    image.data[..n].copy_from_slice(&fill[..n]);
    image.trailing = args::payload(&mut u, 100);
    if let Ok(bytes) = tap!(image.to_bytes()) {
        if let Ok(parsed) = tap!(st::parse(&bytes)) {
            assert_eq!(parsed.to_bytes().as_deref(), Ok(&bytes[..]));
        }
    }
});
