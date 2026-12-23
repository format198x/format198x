//! What reading a TAP and writing it back preserves, for `docs/preservation.md`.

use format198x_sinclair_zx_spectrum_tap::{
    DecodeError, Header, HeaderKind, TapBlock, decode, encode,
};

fn tape() -> Vec<u8> {
    encode(&[
        Header::new(HeaderKind::Code, "SCREEN", 40, 0x4000, 0x8000).block(),
        TapBlock::data((0..40).collect()),
        TapBlock::new(0xFF, Vec::new()),
    ])
}

/// The file with its zero-length entries taken out, which is all `decode`
/// documents dropping.
fn without_empty_entries(file: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = file;
    while let [lo, hi, tail @ ..] = rest {
        let len = usize::from(u16::from_le_bytes([*lo, *hi]));
        if len > 0 {
            out.extend_from_slice(&rest[..2 + len]);
        }
        rest = &tail[len..];
    }
    out
}

/// Every value of every byte, block lengths included.
#[test]
fn every_byte_survives_or_is_refused() {
    let mut file = tape();
    for at in 0..file.len() {
        let original = file[at];
        for value in 0..=255 {
            file[at] = value;
            match decode(&file) {
                Ok(blocks) => assert_eq!(
                    encode(&blocks),
                    without_empty_entries(&file),
                    "byte {at} = {value:#04x}"
                ),
                Err(DecodeError::Truncated { .. } | DecodeError::TrailingByte { .. }) => {}
                Err(other) => panic!("byte {at} = {value:#04x}: {other}"),
            }
        }
        file[at] = original;
    }
}

/// Spectrum names may hold any byte: `$F1` is the keyword `LET`, which some
/// real tapes use to spell a name.
#[test]
#[ignore = "DEFECT #247: a name with a byte above $7F is changed"]
fn every_name_byte_survives_the_header_reader() {
    for byte in 0..=255 {
        let mut payload = Header::new(HeaderKind::Program, "A NAME", 1, 2, 3)
            .block()
            .data;
        payload[1] = byte;
        let header = Header::from_payload(&payload).expect("reads");
        assert_eq!(header.block().data, payload, "name byte {byte:#04x}");
    }
}

/// The length field counts the flag and parity too, so 65,533 bytes fit.
#[test]
#[ignore = "DEFECT #248: a block too long for its length field is written wrongly"]
fn a_block_too_long_for_the_format_is_not_written_wrongly() {
    let block = TapBlock::data(vec![0; 65_534]);
    let blocks = decode(&encode(std::slice::from_ref(&block))).expect("reads back");
    assert_eq!(blocks[0].data, block.data);
}
