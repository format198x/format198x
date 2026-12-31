//! Extended ADFs, built here byte by byte from the layout UAE reads.

use crate::{Error, ExtendedAdf, ExtendedTrack, Image, identify_container};

const SECTORS: usize = 11 * 512;

/// A `UAE-1ADF` image from (type word, bit length, data) entries.
fn image(tracks: &[(u16, u32, &[u8])]) -> Vec<u8> {
    let mut out = b"UAE-1ADF\0\0".to_vec();
    out.extend((tracks.len() as u16).to_be_bytes());
    for (kind, bits, data) in tracks {
        out.extend([0, 0]);
        out.extend(kind.to_be_bytes());
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(bits.to_be_bytes());
    }
    for (_, _, data) in tracks {
        out.extend(*data);
    }
    out
}

/// A `UAE--ADF` image. Tracks past the ones given are empty.
fn old_image(tracks: &[(u16, &[u8])]) -> Vec<u8> {
    let mut out = b"UAE--ADF".to_vec();
    for number in 0..160 {
        let (sync, data) = tracks.get(number).copied().unwrap_or((0, &[]));
        out.extend(sync.to_be_bytes());
        out.extend((data.len() as u16).to_be_bytes());
    }
    for (_, data) in tracks {
        out.extend(*data);
    }
    out
}

fn corrupt(track: Option<u16>, what: &'static str) -> Error {
    Error::CorruptExtendedAdf { track, what }
}

fn unsupported(track: Option<u16>, what: &'static str) -> Error {
    Error::UnsupportedExtendedAdf { track, what }
}

#[test]
fn a_disk_of_mixed_tracks_keeps_each_track_as_stored() {
    let sectors: Vec<u8> = (0..SECTORS).map(|i| (i / 512) as u8).collect();
    // UAE stores the sectors in the space a raw track would need.
    let mut padded = sectors.clone();
    padded.resize(12_668, 0);
    let long = vec![0x92; 13_200];
    let bytes = image(&[
        (0, SECTORS as u32 * 8, &sectors),
        (0, 12_668 * 8, &padded),
        (1, 105_595, &long),
        (1, 0, &[0; 12_668]),
        (0, 0, &[]),
    ]);

    let disk = ExtendedAdf::open(&bytes).expect("a sound image");

    assert_eq!(disk.tracks().len(), 5);
    assert_eq!(disk.track(0, 0), Some(ExtendedTrack::Sectors(&sectors)));
    assert_eq!(disk.track(0, 1), Some(ExtendedTrack::Sectors(&sectors)));
    assert_eq!(
        disk.track(1, 0),
        Some(ExtendedTrack::Raw {
            sync: None,
            data: &long,
            bits: 105_595
        })
    );
    assert_eq!(disk.track(1, 1), Some(ExtendedTrack::Unformatted));
    assert_eq!(disk.track(2, 0), Some(ExtendedTrack::Unformatted));
    assert_eq!(disk.track(2, 1), None);
    assert_eq!(disk.track(0, 2), None);
}

#[test]
fn raw_data_stops_at_the_byte_that_holds_the_last_bit() {
    let bytes = image(&[(1, 33, &[1, 2, 3, 4, 5, 6, 7, 8])]);
    let disk = ExtendedAdf::open(&bytes).expect("a sound image");
    assert_eq!(
        disk.track(0, 0),
        Some(ExtendedTrack::Raw {
            sync: None,
            data: &[1, 2, 3, 4, 5],
            bits: 33
        })
    );
}

#[test]
fn the_older_form_keeps_its_sync_word_apart() {
    let sectors = vec![7; SECTORS];
    let raw = vec![0x55; 12_000];
    let bytes = old_image(&[(0, &sectors), (0xA245, &raw), (0x4489, &[])]);
    let disk = ExtendedAdf::open(&bytes).expect("a sound image");
    assert_eq!(disk.tracks().len(), 160);
    assert_eq!(disk.track(0, 0), Some(ExtendedTrack::Sectors(&sectors)));
    assert_eq!(
        disk.track(0, 1),
        Some(ExtendedTrack::Raw {
            sync: Some(0xA245),
            data: &raw,
            bits: 96_000
        })
    );
    assert_eq!(disk.track(1, 0), Some(ExtendedTrack::Unformatted));
    assert_eq!(disk.track(79, 1), Some(ExtendedTrack::Unformatted));
}

#[test]
fn no_truncation_opens_or_panics() {
    let raw = [0x92; 40];
    let new = image(&[(0, 0, &[1; SECTORS]), (1, 320, &raw)]);
    let old = old_image(&[(0, &[1; SECTORS]), (0x4489, &raw)]);
    for bytes in [new, old] {
        assert!(ExtendedAdf::open(&bytes).is_ok());
        for len in 0..bytes.len() {
            assert!(
                matches!(
                    ExtendedAdf::open(&bytes[..len]),
                    Err(Error::CorruptExtendedAdf { .. })
                ),
                "cut to {len} bytes"
            );
        }
    }
}

#[test]
fn each_fault_names_the_track() {
    let past_the_end = |mut bytes: Vec<u8>| {
        bytes.pop();
        bytes
    };
    let cases = [
        (
            b"DOS\0".to_vec(),
            corrupt(None, "no UAE-1ADF or UAE--ADF signature"),
        ),
        (image(&[]), corrupt(None, "it has no tracks")),
        (
            past_the_end(image(&[(1, 32, &[0; 4]), (1, 32, &[0; 4])])),
            corrupt(Some(1), "its data runs past the end of the file"),
        ),
        (
            image(&[(1, 33, &[0; 4])]),
            corrupt(Some(0), "its bit length is more than its data"),
        ),
        (
            image(&[(1, u32::MAX, &[0; 4])]),
            corrupt(Some(0), "its bit length is more than its data"),
        ),
        (
            image(&[(1, 15, &[0; 4])]),
            corrupt(Some(0), "a raw track needs at least 16 bits"),
        ),
        (
            image(&[(0, 0, &[0; SECTORS - 1])]),
            corrupt(Some(0), "an AmigaDOS track needs 5632 bytes"),
        ),
        (
            image(&[(1, 32, [0; 4].as_slice()); 169]),
            unsupported(None, "it has more than 168 tracks"),
        ),
        (
            image(&[(2, 32, &[0; 4])]),
            unsupported(Some(0), "its type is neither AmigaDOS nor raw"),
        ),
        (
            image(&[(0x0101, 32, &[0; 4])]),
            unsupported(Some(0), "it holds more than one revolution"),
        ),
        (
            image(&[(1, 25_000 * 8, &[0; 25_000])]),
            unsupported(Some(0), "it is a high-density track"),
        ),
        (
            image(&[(0, 0, &[0; 25_000])]),
            unsupported(Some(0), "it is a high-density track"),
        ),
        (
            image(&[(0, 2 * SECTORS as u32 * 8, &[0; 2 * SECTORS])]),
            unsupported(Some(0), "it is a high-density track"),
        ),
    ];
    for (bytes, expected) in cases {
        assert_eq!(ExtendedAdf::open(&bytes), Err(expected));
    }
    assert_eq!(
        corrupt(Some(12), "its bit length is more than its data").to_string(),
        "corrupt extended ADF: track 12: its bit length is more than its data"
    );
    assert_eq!(
        unsupported(None, "it has more than 168 tracks").to_string(),
        "unsupported extended ADF: it has more than 168 tracks"
    );
}

#[test]
fn the_sector_view_still_refuses_both_forms_by_name() {
    for bytes in [image(&[(1, 32, &[0; 4])]), old_image(&[])] {
        assert!(ExtendedAdf::is_extended(&bytes));
        assert_eq!(
            identify_container(&bytes).map(|(name, _)| name),
            Some("extended ADF")
        );
        assert!(matches!(
            Image::open(&bytes),
            Err(Error::UnsupportedContainer {
                format: "extended ADF",
                ..
            })
        ));
    }
    assert!(!ExtendedAdf::is_extended(b"UAE"));
    assert!(!ExtendedAdf::is_extended(&vec![0; crate::DD.len()]));
}
