//! What reading a PRG and writing it back preserves, for `docs/preservation.md`.

use format198x_commodore_c64_prg::{PrgFile, PrgParseError};

#[test]
fn every_byte_survives_a_read_and_write() {
    let file: Vec<u8> = (0..600u16).map(|i| (i % 251) as u8).collect();
    for at in 0..file.len() {
        let mut changed = file.clone();
        changed[at] ^= 0xFF;
        let prg = PrgFile::parse(&changed).expect("parses");
        assert_eq!(prg.encode(), changed, "byte {at}");
    }
}

#[test]
fn every_length_survives_or_is_refused() {
    for len in [0, 1] {
        assert_eq!(
            PrgFile::parse(&vec![0; len]),
            Err(PrgParseError::TooShort { actual: len })
        );
    }
    // The last is one byte more than the C64's address space can hold: the
    // crate reads it, and does not judge whether it could be loaded.
    for len in [2, 3, 2 + 0x1_0000, 3 + 0x1_0000] {
        let file = vec![0xA5; len];
        let prg = PrgFile::parse(&file).expect("parses");
        assert_eq!(prg.encode(), file, "{len} bytes");
    }
}
