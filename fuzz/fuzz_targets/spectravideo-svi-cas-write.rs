#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_spectravideo_svi_cas as svi;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(svi::decode(rest)) {
            assert_eq!(
                svi::encode(&image).as_deref(),
                Ok(rest),
                "decode then encode changed the file"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 5) {
        let mut block = match args::len(&mut u, 5) {
            0 => Vec::new(),
            1 => vec![0x55; args::len(&mut u, 40)],
            _ => args::payload(&mut u, 200),
        };
        // Sometimes plant the block marker in the middle of a block.
        if args::len(&mut u, 6) == 0 {
            let at = args::len(&mut u, block.len());
            block.splice(at..at, svi::BLOCK_MARKER);
        }
        blocks.push(block);
    }
    let Ok(image) = tap!(svi::CasImage::new(blocks.clone())) else {
        assert!(blocks.is_empty() || blocks.iter().any(Vec::is_empty));
        return;
    };
    assert_eq!(image.blocks(), &blocks[..]);
    if let Ok(bytes) = tap!(svi::encode(&image)) {
        // Finding (#196): `CasImage::new` and `encode` refuse only empty blocks, but a block that holds
        // the 17-byte block marker cannot be told from a block boundary, so it reads back as
        // two blocks (or, when the block is the marker itself, as an empty one, which `decode`
        // rejects). Such tapes only get the no-panic check.
        if blocks.iter().any(|b| {
            b.windows(svi::BLOCK_MARKER.len())
                .any(|w| w == svi::BLOCK_MARKER)
        }) {
            probe!(svi::decode(&bytes));
            return;
        }
        match svi::decode(&bytes) {
            Ok(back) => assert_eq!(back.blocks(), &blocks[..], "blocks read back"),
            Err(e) => panic!("the crate wrote a tape its own reader rejects: {e}"),
        }
    }
});
