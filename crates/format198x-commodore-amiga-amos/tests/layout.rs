//! Files written out by hand from the layout in AMOS Professional's `+Verif.s`.

use format198x_commodore_amiga_amos::{AmosFile, BODY_START, Family, HEADER_LEN, ParseError};

/// A file with `header`, `body`, then `banks`.
fn file(header: &[u8; HEADER_LEN], body: &[u8], banks: &[u8]) -> Vec<u8> {
    let length = u32::try_from(body.len()).expect("a short body");
    [&header[..], &length.to_be_bytes(), body, banks].concat()
}

const BASIC: &[u8; HEADER_LEN] = b"AMOS Basic V1.3 ";
const PRO: &[u8; HEADER_LEN] = b"AMOS Pro101V\0\0\0\0";
const NO_BANKS: &[u8] = b"AmBs\0\0";

#[test]
fn a_program_splits_into_its_parts() {
    for (header, family) in [
        (BASIC, Family::Basic),
        (b"AMOS Basic V1.00", Family::Basic),
        (PRO, Family::Pro),
        (b"AMOS Pro   v1.00", Family::Pro),
    ] {
        let bytes = file(header, &[1, 1], NO_BANKS);
        let parsed = AmosFile::parse(&bytes).expect("a program");
        assert_eq!(parsed.family(), family);
        assert_eq!(parsed.header(), header);
        assert_eq!(parsed.body(), [1, 1]);
        assert_eq!(parsed.banks(), NO_BANKS);
    }
}

#[test]
fn the_length_is_high_byte_first() {
    let body = [7; 0x0102];
    let bytes = file(PRO, &body, NO_BANKS);
    assert_eq!(bytes[HEADER_LEN..BODY_START], [0, 0, 1, 2]);
    assert_eq!(AmosFile::parse(&bytes).expect("a program").body(), body);
}

#[test]
fn an_empty_program_and_odd_banks_are_kept() {
    for banks in [NO_BANKS, b"", b"What", b"\0"] {
        let bytes = file(BASIC, b"", banks);
        let parsed = AmosFile::parse(&bytes).expect("a program");
        assert!(parsed.body().is_empty());
        assert_eq!(parsed.banks(), banks);
    }
}

#[test]
fn a_bank_mark_in_the_body_does_not_end_it() {
    let bytes = file(BASIC, b"\x04\x01AmBs\0\0", NO_BANKS);
    let parsed = AmosFile::parse(&bytes).expect("a program");
    assert_eq!(parsed.body(), b"\x04\x01AmBs\0\0");
    assert_eq!(parsed.banks(), NO_BANKS);
}

#[test]
fn a_file_that_ends_early_is_refused() {
    for header in [BASIC, PRO] {
        let bytes = file(header, &[1, 1, 0, 0], b"");
        for len in 0..BODY_START {
            assert_eq!(
                AmosFile::parse(&bytes[..len]),
                Err(ParseError::TooShort { len }),
                "{len}"
            );
        }
        for available in 0..4 {
            let error = AmosFile::parse(&bytes[..BODY_START + available]);
            let declared = 4;
            assert_eq!(
                error,
                Err(ParseError::BodyPastEnd {
                    declared,
                    available
                })
            );
        }
    }
    let mut bytes = file(BASIC, b"", NO_BANKS);
    bytes[HEADER_LEN..BODY_START].fill(0xFF);
    assert_eq!(
        AmosFile::parse(&bytes),
        Err(ParseError::BodyPastEnd {
            declared: u32::MAX,
            available: 6
        })
    );
}

#[test]
fn other_files_are_refused() {
    for bytes in [&b"AMOS V1.1   "[..], b"amos basic v1.3 ", b"AmBk", b"\0"] {
        assert_eq!(AmosFile::parse(bytes), Err(ParseError::NotAmos));
    }
}
