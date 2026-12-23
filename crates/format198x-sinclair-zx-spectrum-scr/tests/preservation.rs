//! What reading an SCR and writing it back preserves, for `docs/preservation.md`.

use format198x_sinclair_zx_spectrum_scr::{DecodeError, FILE_LEN, decode, encode};

#[test]
fn every_byte_survives_a_read_and_write() {
    let mut file: Vec<u8> = (0..FILE_LEN).map(|i| (i % 251) as u8).collect();
    for at in 0..file.len() {
        file[at] ^= 0xFF;
        let screen = decode(&file).expect("decodes");
        assert!(encode(&screen).expect("encodes") == file, "byte {at}");
        file[at] ^= 0xFF;
    }
}

#[test]
fn other_screen_sizes_are_refused() {
    for (len, variant) in [
        (6144, "bitmap with no attributes"),
        (6911, "one byte short"),
        (6913, "one byte over"),
        (6976, "ULAplus palette after the attributes"),
        (12_288, "Timex high colour"),
        (12_289, "Timex high resolution"),
    ] {
        assert!(
            matches!(
                decode(&vec![0; len]),
                Err(DecodeError::WrongLength { actual, .. }) if actual == len
            ),
            "{variant}"
        );
    }
}
