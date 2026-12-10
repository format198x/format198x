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
            let bytes = tap::encode(&blocks);
            // Documented (encode): only blocks whose flag, payload and parity fit a 16-bit length
            // round trip. `encode` has no error path, so a larger block is silently written with its
            // length wrapped and the file no longer decodes. Such tapes only get the no-panic check.
            if blocks
                .iter()
                .any(|b| b.tape_bytes().len() > usize::from(u16::MAX))
            {
                probe!(tap::decode(&bytes));
                return;
            }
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
    let bytes = tap::encode(&blocks);
    // Documented (encode): only blocks whose flag, payload and parity fit a 16-bit length
    // round trip. `encode` has no error path, so a larger block is silently written with its
    // length wrapped and the file no longer decodes. Such tapes only get the no-panic check.
    if blocks
        .iter()
        .any(|b| b.tape_bytes().len() > usize::from(u16::MAX))
    {
        probe!(tap::decode(&bytes));
        return;
    }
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
    if name.is_ascii() {
        // The name field is ten bytes, space padded: longer names are cut, and the trailing
        // padding is not part of the name.
        let expected: String = name.chars().take(tap::NAME_LEN).collect();
        assert_eq!(back.name, expected.trim_end(), "header name");
    }
});
