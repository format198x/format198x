#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_atari_8bit_xex as xex;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(xex::parse(rest)) {
            // Markers between segments are not kept, so compare segments after re-encoding.
            let bytes = xex::encode(&image.segments).expect("parsed segments encode");
            assert_eq!(xex::parse(&bytes).as_ref(), Ok(&image));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut payloads: Vec<(u16, u16, Vec<u8>)> = Vec::new();
    for _ in 0..args::len(&mut u, 5) {
        let start: u16 = match args::len(&mut u, 5) {
            0 => 0xFFFF,
            1 => 0xFFFE,
            2 => 0x02E0,
            _ => args::num(&mut u),
        };
        let size = if args::len(&mut u, 15) == 0 {
            65_536
        } else {
            args::len(&mut u, 400)
        };
        let mut data = args::payload(&mut u, size);
        // Usually the segment is the right length for its range; sometimes it is not.
        let end = match args::len(&mut u, 9) {
            0 => args::num(&mut u),
            _ => {
                if data.is_empty() {
                    data.push(0xFF);
                }
                start.wrapping_add((data.len() - 1) as u16)
            }
        };
        // A payload full of $FF bytes tests that a marker inside data is not mistaken for one.
        if args::len(&mut u, 5) == 0 {
            data.iter_mut().for_each(|b| *b = 0xFF);
        }
        payloads.push((start, end, data));
    }
    let segments: Vec<_> = payloads
        .iter()
        .map(|(start, end, data)| xex::Segment {
            start: *start,
            end: *end,
            data,
        })
        .collect();
    if let Ok(bytes) = tap!(xex::encode(&segments)) {
        let back = xex::parse(&bytes).expect("the crate's own XEX parses");
        assert_eq!(back.segments, segments);
    } else {
        // An error must have a reason in the arguments.
        assert!(
            segments.is_empty()
                || segments.iter().any(|s| s.start == 0xFFFF
                    || s.end < s.start
                    || s.data.len() != usize::from(s.end.wrapping_sub(s.start)) + 1)
        );
    }
});
