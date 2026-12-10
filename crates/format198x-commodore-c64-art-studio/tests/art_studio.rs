//! Integration tests for the C64 Art Studio hires codec: hires bit
//! semantics against the VIC-II standard bitmap mode table, the trailing-pad policy,
//! round-trips, a golden fixture, and typed error paths.

use format198x_commodore_c64_art_studio::{self as art_studio, DecodeError, EncodeError};

/// Golden byte fixture for the patterned test image (see
/// [`patterned_art_studio`]), frozen so a change to the codec's byte output
/// is caught rather than silently re-baselined.
const GOLDEN: &[u8] = include_bytes!("fixtures/pattern.art");

/// A deterministic full-coverage image.
fn patterned_art_studio() -> art_studio::ArtStudio {
    let mut image = art_studio::ArtStudio::blank();
    for (i, b) in image.bitmap.iter_mut().enumerate() {
        *b = ((i * 3) % 256) as u8;
    }
    for (i, b) in image.screen_ram.iter_mut().enumerate() {
        *b = (255 - (i % 256)) as u8;
    }
    image
}

/// Hires semantics from the Commodore 64 Programmer's Reference Guide
/// (Commodore, 1983), chapter 3, on standard bitmap mode: bit 1 -> screen upper nybble, bit 0 -> lower.
#[test]
fn pixels_resolve_to_screen_ram_nybbles() {
    let mut image = art_studio::ArtStudio::blank();
    image.bitmap[0] = 0b1000_0000;
    image.screen_ram[0] = 0x5A;
    assert_eq!(image.pixel(0, 0), Some(true));
    assert_eq!(image.pixel(1, 0), Some(false));
    assert_eq!(image.color_index(0, 0), Some(0x5)); // set -> upper nybble
    assert_eq!(image.color_index(1, 0), Some(0xA)); // clear -> lower nybble
    assert_eq!(image.pixel(320, 0), None);
    assert_eq!(image.pixel(0, 200), None);
}

/// Cell-major bitmap addressing, same fetch order as Koala.
#[test]
fn bitmap_addressing_is_cell_major() {
    assert_eq!(art_studio::bitmap_offset(0, 0), Some(0));
    assert_eq!(art_studio::bitmap_offset(0, 1), Some(1));
    assert_eq!(art_studio::bitmap_offset(8, 0), Some(8)); // next cell right
    assert_eq!(art_studio::bitmap_offset(0, 8), Some(320)); // next cell row
    assert_eq!(art_studio::bitmap_offset(319, 199), Some(7999));
    assert_eq!(art_studio::bitmap_offset(320, 0), None);
}

#[test]
fn encode_emits_canonical_9009_bytes_with_zero_pad() {
    let bytes = art_studio::encode(&patterned_art_studio()).expect("encode");
    assert_eq!(bytes.len(), art_studio::FILE_LEN);
    assert_eq!(&bytes[0..2], &[0x00, 0x20]); // $2000 little-endian
    assert_eq!(&bytes[art_studio::MIN_FILE_LEN..], &[0u8; 7]);
}

#[test]
fn decode_accepts_padless_and_canonical_lengths_and_ignores_the_pad() {
    let image = patterned_art_studio();
    let canonical = art_studio::encode(&image).expect("encode");

    // Canonical 9,009 bytes.
    assert_eq!(art_studio::decode(&canonical).expect("decode"), image);

    // Pad absent: 9,002 bytes.
    let padless = &canonical[..art_studio::MIN_FILE_LEN];
    assert_eq!(art_studio::decode(padless).expect("decode"), image);

    // Non-zero pad bytes are ignored, not preserved.
    let mut noisy = canonical.clone();
    for b in &mut noisy[art_studio::MIN_FILE_LEN..] {
        *b = 0xFF;
    }
    assert_eq!(art_studio::decode(&noisy).expect("decode"), image);
}

#[test]
fn round_trip_is_lossless() {
    let image = patterned_art_studio();
    let bytes = art_studio::encode(&image).expect("encode");
    let decoded = art_studio::decode(&bytes).expect("decode");
    assert_eq!(decoded, image);
    assert_eq!(art_studio::encode(&decoded).expect("re-encode"), bytes);
}

#[test]
fn golden_bytes_are_frozen() {
    let bytes = art_studio::encode(&patterned_art_studio()).expect("encode");
    assert_eq!(
        bytes, GOLDEN,
        "encoding the patterned image produced different bytes than the golden fixture"
    );
}

#[test]
fn decode_rejects_wrong_lengths() {
    for len in [0, art_studio::MIN_FILE_LEN - 1, art_studio::FILE_LEN + 1] {
        let err = art_studio::decode(&vec![0u8; len]).expect_err("must reject");
        assert!(
            matches!(err, DecodeError::WrongLength { actual, .. } if actual == len),
            "unexpected error for length {len}: {err:?}"
        );
    }
}

#[test]
fn decode_rejects_wrong_load_address() {
    let mut bytes = art_studio::encode(&art_studio::ArtStudio::blank()).expect("encode");
    bytes[1] = 0x60; // $6000 (Koala's address) instead of $2000
    assert!(matches!(
        art_studio::decode(&bytes),
        Err(DecodeError::BadMagic { .. })
    ));
}

#[test]
fn encode_rejects_wrong_section_lengths() {
    let mut image = art_studio::ArtStudio::blank();
    image.bitmap.push(0);
    assert!(matches!(
        art_studio::encode(&image),
        Err(EncodeError::WrongLength {
            what: "Art Studio bitmap",
            ..
        })
    ));

    let mut image = art_studio::ArtStudio::blank();
    image.screen_ram.truncate(999);
    assert!(matches!(
        art_studio::encode(&image),
        Err(EncodeError::WrongLength {
            what: "Art Studio screen RAM",
            ..
        })
    ));
}

#[test]
fn golden_round_trips_byte_for_byte() {
    let decoded = format198x_commodore_c64_art_studio::decode(GOLDEN).expect("decodes");
    let reencoded = format198x_commodore_c64_art_studio::encode(&decoded).expect("re-encodes");
    assert_eq!(reencoded, GOLDEN);
}

#[test]
fn wrong_load_address_is_rejected() {
    let mut bytes = GOLDEN.to_vec();
    bytes[0] = 0x00;
    bytes[1] = 0x10;
    assert!(format198x_commodore_c64_art_studio::decode(&bytes).is_err());
}

#[test]
fn malformed_input_never_panics() {
    for len in [
        0usize,
        1,
        art_studio::MIN_FILE_LEN - 1,
        art_studio::FILE_LEN + 1,
        20000,
    ] {
        let bytes = vec![0u8; len];
        assert!(
            format198x_commodore_c64_art_studio::decode(&bytes).is_err(),
            "length {len} should be rejected, not accepted"
        );
    }
}
