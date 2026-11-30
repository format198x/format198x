//! Integration tests for the planar surface: [`ilbm::decode_planar`] keeps
//! the bitplanes as the BODY stores them, and the chunky [`ilbm::decode`]
//! must agree with it for every image.

use format198x_commodore_amiga_ilbm::{self as ilbm, Compression, Ilbm};

const UNCOMPRESSED: &[u8] = include_bytes!("fixtures/pattern-uncompressed.iff");
const BYTERUN1: &[u8] = include_bytes!("fixtures/pattern-byterun1.iff");

/// A deterministic image whose pixels use every one of its planes.
fn image(width: u16, height: u16, n_planes: u8) -> Ilbm {
    let mask = if n_planes == 8 {
        0xFF
    } else {
        (1u8 << n_planes) - 1
    };
    let pixels = (0..usize::from(width) * usize::from(height))
        .map(|i| ((i * 7 + i / 3) as u8) & mask)
        .collect();
    Ilbm {
        width,
        height,
        n_planes,
        palette: vec![[0x11, 0x22, 0x33]; 4],
        pixels,
        camg: ilbm::CAMG_HIRES,
        x_aspect: 5,
        y_aspect: 11,
    }
}

/// Every width class that matters for row padding (one byte, an odd byte
/// count, exactly a word, a word plus a bit), at every plane count, under
/// both compressions.
fn encoded_variety() -> Vec<Vec<u8>> {
    let mut files = vec![UNCOMPRESSED.to_vec(), BYTERUN1.to_vec()];
    for width in [1u16, 7, 9, 16, 17, 33] {
        for n_planes in 1..=8 {
            for compression in [Compression::None, Compression::ByteRun1] {
                let file = ilbm::encode(&image(width, 3, n_planes), compression)
                    .expect("test image encodes");
                files.push(file);
            }
        }
    }
    files
}

/// Rebuild an uncompressed file from [`ilbm::encode`] with `masking = 1` and
/// a mask scanline of `0xFF` after each row's planes. The encoder writes BODY
/// last, so the file is everything before BODY plus a new BODY.
fn with_mask_plane(image: &Ilbm) -> Vec<u8> {
    let plain = ilbm::encode(image, Compression::None).expect("test image encodes");
    let body_at = plain
        .windows(4)
        .position(|w| w == b"BODY")
        .expect("encoder writes BODY");
    let row_len = ilbm::row_bytes(image.width);
    let planes = usize::from(image.n_planes);
    let old_body = &plain[body_at + 8..];

    let mut body = Vec::new();
    for row in old_body.chunks_exact(row_len * planes) {
        body.extend_from_slice(row);
        body.extend(std::iter::repeat_n(0xFF, row_len));
    }

    let mut out = plain[..body_at].to_vec();
    let bmhd_at = out
        .windows(4)
        .position(|w| w == b"BMHD")
        .expect("encoder writes BMHD");
    out[bmhd_at + 8 + 9] = 1; // masking = mskHasMask
    out.extend_from_slice(b"BODY");
    out.extend_from_slice(&u32::try_from(body.len()).expect("small").to_be_bytes());
    out.extend_from_slice(&body);
    let form_len = u32::try_from(out.len() - 8).expect("small");
    out[4..8].copy_from_slice(&form_len.to_be_bytes());
    out
}

#[test]
fn chunky_decode_agrees_with_planar_decode() {
    for file in encoded_variety() {
        let chunky = ilbm::decode(&file).expect("decodes");
        let planar = ilbm::decode_planar(&file).expect("decodes planar");
        assert_eq!(planar.to_ilbm(), chunky);
    }
}

#[test]
fn each_plane_holds_its_bit_of_every_pixel() {
    for file in encoded_variety() {
        let chunky = ilbm::decode(&file).expect("decodes");
        let planar = ilbm::decode_planar(&file).expect("decodes planar");
        let width = usize::from(chunky.width);
        let row_len = planar.row_bytes();
        for bit in 0..chunky.n_planes {
            let plane = planar.plane(bit).expect("plane in range");
            for (i, &pixel) in chunky.pixels.iter().enumerate() {
                let (x, y) = (i % width, i / width);
                let set = plane[y * row_len + x / 8] & (0x80 >> (x % 8)) != 0;
                assert_eq!(set, pixel & (1 << bit) != 0, "plane {bit} pixel {x},{y}");
            }
        }
    }
}

#[test]
fn planes_hold_the_uncompressed_body_rows_unchanged() {
    // An uncompressed BODY interleaves one row of each plane per image row,
    // so plane p row y must be the BODY bytes at (y * planes + p) * row_len.
    let planar = ilbm::decode_planar(UNCOMPRESSED).expect("fixture decodes");
    let body_at = UNCOMPRESSED
        .windows(4)
        .position(|w| w == b"BODY")
        .expect("fixture has BODY");
    let body = &UNCOMPRESSED[body_at + 8..];
    let row_len = planar.row_bytes();
    let planes = usize::from(planar.n_planes());
    for p in 0..planar.n_planes() {
        let plane = planar.plane(p).expect("plane in range");
        for y in 0..usize::from(planar.height()) {
            let from_body = &body[(y * planes + usize::from(p)) * row_len..][..row_len];
            assert_eq!(&plane[y * row_len..][..row_len], from_body);
        }
    }
}

#[test]
fn planar_geometry_and_metadata_match_the_header() {
    let original = image(17, 5, 3);
    let planar =
        ilbm::decode_planar(&ilbm::encode(&original, Compression::ByteRun1).expect("encodes"))
            .expect("decodes");
    assert_eq!(planar.width(), 17);
    assert_eq!(planar.height(), 5);
    assert_eq!(planar.n_planes(), 3);
    assert_eq!(planar.row_bytes(), 4); // 17 pixels -> 3 bytes -> one padded word pair
    assert_eq!(planar.plane_len(), 4 * 5);
    assert_eq!(planar.palette(), original.palette.as_slice());
    assert_eq!(planar.camg(), ilbm::CAMG_HIRES);
    assert_eq!((planar.x_aspect(), planar.y_aspect()), (5, 11));
}

#[test]
fn mask_scanlines_are_read_but_are_not_planes() {
    let original = image(17, 5, 3);
    let masked = with_mask_plane(&original);
    let planar = ilbm::decode_planar(&masked).expect("masked file decodes");
    let unmasked =
        ilbm::decode_planar(&ilbm::encode(&original, Compression::None).expect("encodes"))
            .expect("decodes");
    assert_eq!(planar.n_planes(), 3);
    assert_eq!(planar.plane(3), None);
    for p in 0..3 {
        assert_eq!(planar.plane(p), unmasked.plane(p), "plane {p}");
    }
    assert_eq!(
        ilbm::decode(&masked).expect("decodes").pixels,
        original.pixels
    );
}

#[test]
fn a_plane_past_the_count_is_none() {
    let mut planar = ilbm::decode_planar(BYTERUN1).expect("fixture decodes");
    let count = planar.n_planes();
    assert!(planar.plane(count - 1).is_some());
    assert_eq!(planar.plane(count), None);
    assert_eq!(planar.plane_mut(count), None);
    assert_eq!(planar.plane(u8::MAX), None);
}

#[test]
fn editing_a_plane_changes_only_that_bit_of_the_pixel() {
    let original = image(17, 5, 3);
    let mut planar =
        ilbm::decode_planar(&ilbm::encode(&original, Compression::None).expect("encodes"))
            .expect("decodes");
    let row_len = planar.row_bytes();
    // Toggle plane 2 at pixel (9, 1): byte 1 of row 1, bit 0x40.
    planar.plane_mut(2).expect("plane in range")[row_len + 1] ^= 0x40;
    let edited = planar.to_ilbm();
    for (i, (&before, &after)) in original.pixels.iter().zip(&edited.pixels).enumerate() {
        let expected = if i == 17 + 9 { before ^ 0b100 } else { before };
        assert_eq!(after, expected, "pixel {i}");
    }
}

#[test]
fn write_chunky_replaces_whatever_the_buffer_held() {
    let planar = ilbm::decode_planar(BYTERUN1).expect("fixture decodes");
    let expected = ilbm::decode(BYTERUN1).expect("fixture decodes").pixels;
    for start in [Vec::new(), vec![0xAA; 3], vec![0x55; expected.len() * 2]] {
        let mut pixels = start;
        planar.write_chunky(&mut pixels);
        assert_eq!(pixels, expected);
    }
}

#[test]
fn planar_decode_rejects_what_chunky_decode_rejects() {
    for len in 0..BYTERUN1.len() {
        let prefix = &BYTERUN1[..len];
        assert_eq!(
            ilbm::decode_planar(prefix).err(),
            ilbm::decode(prefix).err(),
            "prefix of {len} bytes"
        );
        assert!(
            ilbm::decode_planar(prefix).is_err(),
            "prefix of {len} bytes"
        );
    }
}
