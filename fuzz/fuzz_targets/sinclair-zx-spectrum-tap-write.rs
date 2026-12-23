#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_tap as tap;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(blocks) = tap!(tap::decode(rest)) {
            // Decoding skips zero-length blocks, so compare the blocks, not the bytes.
            let bytes = tap::encode(&blocks).expect("a decoded tape fits");
            assert_eq!(tap::decode(&bytes).as_deref(), Ok(&blocks[..]));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        let flag: u8 = args::num(&mut u);
        // Block lengths are 16 bits: flag + data + parity must fit, and one in sixteen
        // blocks is sized to test that edge.
        let size = match args::len(&mut u, 15) {
            0 => 65_533 + args::len(&mut u, 3),
            1 => 70_000,
            _ => 300,
        };
        let payload = args::payload(&mut u, size);
        let parity = match args::len(&mut u, 3) {
            0 => tap::Parity::Computed,
            1 => tap::Parity::Stored(args::num(&mut u)),
            2 => tap::Parity::Missing,
            _ => tap::Parity::Computed,
        };
        blocks.push(tap::TapBlock::new(flag, payload).with_parity(parity));
    }
    // Documented (encode `# Errors`): the first block whose flag, payload and parity do not
    // fit a 16-bit length is refused.
    let too_long = blocks
        .iter()
        .map(|b| b.tape_bytes().len())
        .enumerate()
        .find(|&(_, len)| len > usize::from(u16::MAX));
    let bytes = match (tap!(tap::encode(&blocks)), too_long) {
        (Ok(bytes), None) => bytes,
        (Err(error), Some((index, len))) => {
            assert_eq!(error, tap::EncodeError::BlockTooLong { index, len });
            return;
        }
        (result, _) => panic!("encode gave {result:?} for longest block {too_long:?}"),
    };
    let decoded = tap::decode(&bytes).expect("the crate's own TAP decodes");
    assert_eq!(decoded.len(), blocks.len(), "block count");
    for (back, block) in decoded.iter().zip(&blocks) {
        assert_eq!(back.flag, block.flag);
        assert_eq!(back.tape_bytes(), block.tape_bytes(), "bytes on tape");
        // A block with no parity byte reads back with its last data byte as parity: the
        // file has no way to tell the two apart, so only an empty one compares equal.
        if block.parity != tap::Parity::Missing || block.data.is_empty() {
            assert_eq!(back.data, block.data, "payload");
            assert_eq!(back.written_parity(), block.written_parity(), "parity byte");
        }
    }
    // Headers.
    let kinds = [
        tap::HeaderKind::Program,
        tap::HeaderKind::NumberArray,
        tap::HeaderKind::CharacterArray,
        tap::HeaderKind::Code,
    ];
    let kind = kinds[args::len(&mut u, 3)];
    let ascii = args::flag(&mut u);
    let name = if ascii {
        args::name(&mut u, 14)
    } else {
        args::name_from(&mut u, 12, b"ab")
    };
    let (length, p1, p2): (u16, u16, u16) =
        (args::num(&mut u), args::num(&mut u), args::num(&mut u));
    let header = tap::Header::new(kind, &name, length, p1, p2);
    let block = header.block();
    assert!(block.is_header());
    assert_eq!(block.data.len(), tap::HEADER_PAYLOAD);
    let back = tap::Header::from_payload(&block.data).expect("the crate's own header parses");
    assert_eq!(
        (back.kind, back.length, back.param1, back.param2),
        (kind, length, p1, p2)
    );
    // The name field is ten bytes, space padded: longer names are cut, trailing spaces are not
    // part of the name, and a char with no byte is written as `?`.
    let expected: String = name
        .chars()
        .map(|c| if u32::from(c) > 0xFF { '?' } else { c })
        .take(tap::NAME_LEN)
        .collect();
    assert_eq!(back.name, expected.trim_end_matches(' '), "header name");
});
