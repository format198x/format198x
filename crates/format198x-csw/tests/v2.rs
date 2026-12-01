use format198x_csw::{SIGNATURE, decode};
use std::num::NonZeroU32;

const RLE: &[u8] = &[1, 0, 0, 1, 0, 0, 2];
// Python zlib.compress(bytes([1, 0, 0, 1, 0, 0, 2])).
const ZRLE: &[u8] = &[
    0x78, 0x9c, 0x63, 0x64, 0x60, 0x60, 0x64, 0x60, 0x60, 0x02, 0, 0, 0x14, 0, 0x05,
];

fn recording(codec: u8, rate: u32, count: u32, extension: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = SIGNATURE.to_vec();
    bytes.extend([2, 0]);
    bytes.extend(rate.to_le_bytes());
    bytes.extend(count.to_le_bytes());
    bytes.extend([
        codec,
        1,
        u8::try_from(extension.len()).expect("extension size"),
    ]);
    bytes.extend(b"Test writer\0\0\0\0\0");
    bytes.extend(extension);
    bytes.extend(payload);
    bytes
}

#[test]
fn reads_both_v2_encodings_and_preserves_the_original_bytes() {
    for (codec, payload) in [(1, RLE), (2, ZRLE)] {
        let bytes = recording(codec, 96_000, 3, &[0xaa, 0xbb], payload);
        let tape = decode(&bytes).expect("v2 CSW");
        assert_eq!(tape.sample_rate().get(), 96_000);
        assert!(tape.initial_high());
        assert_eq!(tape.pulse_count(), 3);
        assert_eq!(
            tape.pulse_lengths()
                .map(NonZeroU32::get)
                .collect::<Vec<_>>(),
            [1, 256, 2]
        );
        assert_eq!(tape.as_bytes(), bytes);
    }
}

#[test]
fn verifies_header_fields_and_declared_count() {
    use format198x_csw::Error;

    let extended = recording(1, 96_000, 3, &[0xaa, 0xbb], RLE);
    assert_eq!(decode(&extended[..51]), Err(Error::TruncatedHeader));
    assert_eq!(
        decode(&extended[..53]),
        Err(Error::TruncatedHeaderExtension)
    );
    assert_eq!(
        decode(&recording(1, 0, 3, &[], RLE)),
        Err(Error::ZeroSampleRate)
    );
    assert_eq!(
        decode(&recording(3, 96_000, 3, &[], RLE)),
        Err(Error::UnsupportedCompression(3))
    );
    for (codec, payload) in [(1, RLE), (2, ZRLE)] {
        for declared in [2, 4, 7] {
            assert_eq!(
                decode(&recording(codec, 96_000, declared, &[], payload)),
                Err(Error::PulseCount {
                    declared,
                    actual: 3
                })
            );
        }
    }
    assert_eq!(
        decode(&recording(1, 96_000, 2, &[], &[1, 0])),
        Err(Error::TruncatedPulse { offset: 53 })
    );
    assert_eq!(
        decode(&recording(1, 96_000, 1, &[], &[0; 5])),
        Err(Error::ZeroPulse { offset: 52 })
    );
}

#[test]
fn checks_zlib_integrity_and_limits_expansion() {
    use format198x_csw::{Error, decode_with_limit};

    let mut corrupt = ZRLE.to_vec();
    *corrupt.last_mut().expect("checksum") ^= 1;
    let mut trailing = ZRLE.to_vec();
    trailing.push(0);
    for payload in [
        corrupt.as_slice(),
        trailing.as_slice(),
        &ZRLE[..ZRLE.len() - 1],
    ] {
        assert_eq!(
            decode(&recording(2, 96_000, 3, &[], payload)),
            Err(Error::InvalidZrle)
        );
    }

    // Python zlib.compress(b"\x01" * 64). A declaration of one pulse leaves
    // enough room for either RLE form of that pulse, never 64 output bytes.
    let many_pulses = [0x78, 0x9c, 0x63, 0x64, 0xa4, 0x0c, 0, 0, 8, 0x60, 0, 0x41];
    assert_eq!(
        decode(&recording(2, 96_000, 1, &[], &many_pulses)),
        Err(Error::ZrleOutputLimit { limit: 5 })
    );
    assert_eq!(
        decode_with_limit(&recording(2, 96_000, 3, &[], b"broken zlib"), 2),
        Err(Error::PulseLimit { limit: 2 })
    );
    assert_eq!(
        decode_with_limit(&recording(1, 96_000, 2, &[], RLE), 2),
        Err(Error::PulseLimit { limit: 2 })
    );
    assert!(decode_with_limit(&recording(2, 96_000, 3, &[], ZRLE), 3).is_ok());
}
