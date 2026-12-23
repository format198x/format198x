//! The codec against bytes the Jupiter Ace's own ROM saved.
//!
//! I ran the 8 KB ROM (SHA-256 `6c898799…b6d2d`) in Emu198x, typed the
//! commands below and decoded the pulses it wrote to the MIC line. The flag
//! byte each block starts with on tape is left out, as TAP leaves it out.

use format198x_jupiter_ace_tap::{
    Block, DecodeError, EncodeError, FileKind, Header, decode, encode,
};

/// `CREATE zip`, then `SAVE tape`.
const DICTIONARY: &[u8] = &[
    0x1a, 0x00, 0x00, 0x74, 0x61, 0x70, 0x65, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x0a, 0x00, 0x51,
    0x3c, 0x58, 0x3c, 0x4c, 0x3c, 0x4c, 0x3c, 0x4f, 0x3c, 0x5b, 0x3c, 0x17, //
    0x0b, 0x00, 0x5a, 0x49, 0xd0, 0x07, 0x00, 0x49, 0x3c, 0x03, 0xec, 0x0f, 0x51,
];

/// The header from `15360 20 BSAVE sysvar`.
const BYTES_HEADER: &[u8] = &[
    0x20, 0x73, 0x79, 0x73, 0x76, 0x61, 0x72, 0x20, 0x20, 0x20, 0x20, 0x14, 0x00, 0x00, 0x3c, 0x20,
    0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x14,
];

#[test]
fn reads_a_dictionary_the_rom_saved() {
    let blocks = decode(DICTIONARY).expect("decodes");
    assert_eq!(blocks.len(), 2);
    assert!(blocks.iter().all(Block::parity_ok));
    let header = Header::parse(&blocks[0]).expect("a header");
    assert_eq!(header.kind(), FileKind::Dictionary);
    assert_eq!(header.trimmed_name(), b"tape");
    assert_eq!(header.address, 0x3C51);
    assert_eq!(usize::from(header.length), blocks[1].payload().len());
    assert_eq!(header.to_block(), blocks[0]);
    assert_eq!(encode(&blocks).expect("encodes"), DICTIONARY);
}

#[test]
fn builds_the_header_the_rom_builds_for_bytes() {
    let header = Header::bytes(*b"sysvar    ", 15360, 20);
    assert_eq!(header.to_block().bytes, BYTES_HEADER);
    assert_eq!(header.kind(), FileKind::Bytes);
}

#[test]
fn the_parity_leaves_out_the_flag() {
    let data = Block::with_parity(&[0x5a, 0x49, 0xd0, 0x07, 0x00, 0x49, 0x3c, 0x03, 0xec, 0x0f]);
    assert_eq!(data.bytes.last(), Some(&0x51));
}

#[test]
fn damaged_blocks_survive_a_round_trip() {
    let mut tape = DICTIONARY.to_vec();
    *tape.last_mut().expect("bytes") ^= 1;
    tape.extend_from_slice(&[0, 0]);
    let blocks = decode(&tape).expect("decodes");
    assert!(!blocks[1].parity_ok());
    assert_eq!(blocks[2], Block::default());
    assert!(!blocks[2].parity_ok());
    assert!(blocks[2].payload().is_empty());
    assert_eq!(encode(&blocks).expect("encodes"), tape);
}

#[test]
fn a_block_of_another_length_is_not_a_header() {
    assert_eq!(Header::parse(&Block::with_parity(&[0; 24])), None);
    assert_eq!(Header::parse(&Block::with_parity(&[0; 26])), None);
}

#[test]
fn an_image_that_ends_early_says_where() {
    assert_eq!(decode(&[]), Ok(vec![]));
    assert_eq!(decode(&[5]), Err(DecodeError::TruncatedLength { at: 0 }));
    assert_eq!(
        decode(&DICTIONARY[..DICTIONARY.len() - 1]),
        Err(DecodeError::TruncatedBlock {
            at: 28,
            expected: 11,
            available: 10,
        })
    );
}

#[test]
fn a_block_past_the_length_word_is_refused() {
    let longest = Block {
        bytes: vec![0; 0xFFFF],
    };
    assert!(encode(core::slice::from_ref(&longest)).is_ok());
    let too_long = Block {
        bytes: vec![0; 0x1_0000],
    };
    assert_eq!(
        encode(&[longest, too_long]),
        Err(EncodeError::BlockTooLong {
            index: 1,
            length: 0x1_0000,
        })
    );
}
