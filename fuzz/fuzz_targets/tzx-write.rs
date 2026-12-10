#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_tzx as tzx;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(tzx::decode(rest)) {
            assert_eq!(
                tzx::encode(&image),
                rest,
                "decode then encode changed the file"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 8) {
        if args::len(&mut u, 3) == 0 {
            // Standard speed data: the length field is 16 bits.
            let size = if args::flag(&mut u) { 70_000 } else { 400 };
            let body = args::payload(&mut u, size);
            let pause: u16 = args::num(&mut u);
            let made = tap!(tzx::Block::standard_speed(pause, &body));
            match made {
                Ok(block) => {
                    assert!(body.len() <= 65_535);
                    assert_eq!(block.id(), 0x10);
                    assert_eq!(&block.payload()[..2], &pause.to_le_bytes());
                    assert_eq!(&block.payload()[4..], &body[..]);
                    blocks.push(block);
                }
                Err(_) => assert!(body.len() > 65_535),
            }
            continue;
        }
        // Any id with any bytes: find a prefix of the bytes that frames exactly.
        let id: u8 = args::num(&mut u);
        let bytes = args::payload(&mut u, 400);
        for n in 0..=bytes.len().min(80) {
            if let Ok(block) = tzx::Block::new(id, bytes[..n].to_vec()) {
                assert_eq!((block.id(), block.payload()), (id, &bytes[..n]));
                blocks.push(block);
                break;
            }
        }
    }
    let version = tzx::Version::new(args::num(&mut u), args::num(&mut u));
    let image = tzx::Tzx::new(version, blocks);
    let bytes = tzx::encode(&image);
    let back = tzx::decode(&bytes).expect("the crate's own TZX decodes");
    assert_eq!(back, image);
});
