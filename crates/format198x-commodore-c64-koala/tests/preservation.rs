//! What reading a Koala file and writing it back preserves, for
//! `docs/preservation.md`.

use format198x_commodore_c64_koala::{DecodeError, FILE_LEN, LOAD_ADDRESS, decode, encode};

fn file() -> Vec<u8> {
    let mut file: Vec<u8> = (0..FILE_LEN).map(|i| (i % 251) as u8).collect();
    file[..2].copy_from_slice(&LOAD_ADDRESS.to_le_bytes());
    file
}

#[test]
fn every_byte_survives_or_is_refused() {
    let mut file = file();
    for at in 0..file.len() {
        file[at] ^= 0xFF;
        if at < 2 {
            // The load address is the only signature a Koala file has.
            assert!(
                matches!(decode(&file), Err(DecodeError::BadMagic { .. })),
                "byte {at}"
            );
        } else {
            // This includes the colour RAM's upper nybbles, which the C64 ignores.
            let image = decode(&file).expect("decodes");
            assert!(encode(&image).expect("encodes") == file, "byte {at}");
        }
        file[at] ^= 0xFF;
    }
}

#[test]
fn other_lengths_are_refused() {
    for (len, variant) in [
        (FILE_LEN - 2, "no load address"),
        (FILE_LEN - 1, "no background colour"),
        (FILE_LEN + 1, "one byte over"),
    ] {
        let mut bytes = file();
        bytes.resize(len, 0);
        assert!(
            matches!(
                decode(&bytes),
                Err(DecodeError::WrongLength { actual, .. }) if actual == len
            ),
            "{variant}"
        );
    }
}
