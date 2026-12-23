#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_jupiter_ace_tap as ace;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(blocks) = tap!(ace::decode(rest)) {
            for block in &blocks {
                if let Some(header) = ace::Header::parse(block) {
                    assert_eq!(header.to_block().payload(), block.payload());
                }
            }
            let bytes = ace::encode(&blocks).expect("decoded blocks encode");
            assert_eq!(bytes, rest, "decode then encode changed the file");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        if args::flag(&mut u) {
            let mut name = [b' '; ace::NAME_LEN];
            name.copy_from_slice(&args::exact(&mut u, ace::NAME_LEN));
            let header = ace::Header::bytes(name, args::num(&mut u), args::num(&mut u));
            let block = header.to_block();
            assert_eq!(ace::Header::parse(&block), Some(header));
            blocks.push(block);
        } else {
            let size = match args::len(&mut u, 12) {
                0 => 65_535,
                1 => 0,
                _ => args::len(&mut u, 400),
            };
            let payload = args::payload(&mut u, size);
            let block = ace::Block::with_parity(&payload);
            assert_eq!(block.payload(), payload);
            assert!(block.parity_ok());
            blocks.push(block);
        }
    }
    match tap!(ace::encode(&blocks)) {
        Ok(bytes) => assert_eq!(ace::decode(&bytes).as_ref(), Ok(&blocks)),
        Err(_) => assert!(blocks.iter().any(|block| block.bytes.len() > 0xFFFF)),
    }
});
