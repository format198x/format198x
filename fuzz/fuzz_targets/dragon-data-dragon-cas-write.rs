#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_dragon_data_dragon_cas as cas;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(cas::parse_cas(rest)) {
            // Documented: the stored checksum is written back, so a bad one survives. Leader
            // bytes after the last block are not represented, so only the blocks compare.
            let bytes = cas::encode_cas(&image.blocks).expect("parsed blocks encode");
            let again = cas::parse_cas(&bytes).expect("re-encoded CAS parses");
            assert_eq!(again.blocks.len(), image.blocks.len());
            for (a, b) in again.blocks.iter().zip(&image.blocks) {
                assert_eq!(
                    (
                        a.leader_len,
                        a.block_type,
                        &a.data,
                        a.checksum,
                        a.checksum_valid,
                        &a.header
                    ),
                    (
                        b.leader_len,
                        b.block_type,
                        &b.data,
                        b.checksum,
                        b.checksum_valid,
                        &b.header
                    )
                );
            }
        }
        if let Ok(image) = tap!(cas::parse_cas_tolerant(rest)) {
            probe!(image.ignored_byte_count());
            probe!(cas::encode_cas(&image.blocks));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        let size = match args::len(&mut u, 9) {
            0 => 255 + args::len(&mut u, 3),
            1 => 15,
            _ => args::len(&mut u, 80),
        };
        let kind = [0u8, 1, 0xFF, args::num(&mut u)][args::len(&mut u, 3)];
        let mut block =
            cas::CasBlock::new(kind, args::payload(&mut u, size), args::len(&mut u, 300));
        // Sometimes store a checksum that is wrong.
        if args::len(&mut u, 7) == 0 {
            block.checksum = args::num(&mut u);
        }
        blocks.push(block);
    }
    let Ok(bytes) = tap!(cas::encode_cas(&blocks)) else {
        assert!(blocks.iter().any(|b| b.data.len() > 255));
        return;
    };
    let image = cas::parse_cas(&bytes).expect("the crate's own CAS parses");
    assert_eq!(image.blocks.len(), blocks.len());
    for (read, sent) in image.blocks.iter().zip(&blocks) {
        assert_eq!(read.leader_len, sent.leader_len, "leader length");
        assert_eq!(read.block_type, sent.block_type);
        assert_eq!(read.data, sent.data);
        assert_eq!(read.checksum, sent.checksum, "stored checksum");
        let good = cas::checksum_for(sent.block_type, sent.data.len() as u8, &sent.data);
        assert_eq!(read.calculated_checksum, good);
        assert_eq!(read.checksum_valid, sent.checksum == good, "checksum flag");
        assert_eq!(
            read.header.is_some(),
            sent.block_type == 0 && sent.data.len() == 15
        );
        if let (Some(a), Some(b)) = (&read.header, &sent.header) {
            assert_eq!(a, b);
        }
    }
    assert_eq!(
        image.checksums_valid(),
        image
            .blocks
            .iter()
            .all(|b| b.checksum == b.calculated_checksum)
    );
    probe!(cas::parse_cas_tolerant(&bytes));
});
