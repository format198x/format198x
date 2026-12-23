//! What decoding an ILBM and encoding it again preserves, for
//! `docs/preservation.md`.

use format198x_commodore_amiga_ilbm::{Compression, Ilbm, decode, decode_planar, encode};

/// An 8 x 2 image in two planes. Rows are padded to 16 pixels.
fn image() -> Ilbm {
    Ilbm {
        width: 8,
        height: 2,
        n_planes: 2,
        palette: vec![[0, 0, 0], [255, 0, 0], [0, 255, 0], [0, 0, 255]],
        pixels: vec![0, 1, 2, 3, 3, 2, 1, 0, 1, 1, 2, 2, 3, 3, 0, 0],
        camg: 0x8004,
        x_aspect: 10,
        y_aspect: 11,
    }
}

/// Where the payload of the first chunk called `id` starts.
fn payload(file: &[u8], id: &[u8; 4]) -> usize {
    file.windows(4).position(|w| w == id).expect("chunk") + 8
}

/// The file with a chunk added at the end of its FORM.
fn with_chunk(file: &[u8], id: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = file.to_vec();
    out.extend_from_slice(id);
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(data);
    let form_len = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&form_len.to_be_bytes());
    out
}

fn write_back(file: &[u8]) -> Vec<u8> {
    encode(&decode(file).expect("decodes"), Compression::None).expect("encodes")
}

/// Changes each payload byte in turn, and lists the ones whose change is lost.
#[test]
fn only_these_bytes_are_dropped() {
    let mut file = encode(&image(), Compression::None).expect("encodes");
    assert_eq!(write_back(&file), file);
    let bmhd = payload(&file, b"BMHD");
    let body = payload(&file, b"BODY");
    let payloads = [
        bmhd..bmhd + 20,
        payload(&file, b"CMAP")..payload(&file, b"CMAP") + 12,
        payload(&file, b"CAMG")..payload(&file, b"CAMG") + 4,
        body..body + 8,
    ];
    let mut dropped = Vec::new();
    for at in payloads.into_iter().flatten() {
        file[at] ^= 0x01;
        if decode(&file).is_ok() && write_back(&file) != file {
            dropped.push(at);
        }
        file[at] ^= 0x01;
    }

    // BMHD x and y, pad, transparent colour, and page width and height.
    let mut expected: Vec<usize> = [4, 5, 6, 7, 11, 12, 13, 16, 17, 18, 19]
        .map(|field| bmhd + field)
        .to_vec();
    // The page size is written as the image size, so a new width changes the
    // page width too. A new height needs more BODY than there is: refused.
    expected.push(bmhd + 1);
    // The second byte of each row in each plane: pixels 8 to 15 of an 8-pixel row.
    expected.extend([1, 3, 5, 7].map(|pad| body + pad));
    expected.sort_unstable();
    dropped.sort_unstable();
    assert_eq!(dropped, expected);
}

/// Masking 1 adds a mask row after each row's planes; 2 names a transparent
/// colour. Both are read as masking 0.
#[test]
fn masks_are_dropped() {
    let file = encode(&image(), Compression::None).expect("encodes");
    let masking = payload(&file, b"BMHD") + 9;
    let body = payload(&file, b"BODY");

    let mut transparent = file.clone();
    transparent[masking] = 2;
    assert_eq!(write_back(&transparent), file);

    let mut masked = file[..body].to_vec();
    for row in file[body..].chunks(4) {
        masked.extend_from_slice(row);
        masked.extend_from_slice(&[0xFF, 0]);
    }
    masked[masking] = 1;
    masked[body - 1] = 12;
    let form_len = (masked.len() - 8) as u32;
    masked[4..8].copy_from_slice(&form_len.to_be_bytes());
    assert_eq!(write_back(&masked), file);
}

#[test]
fn planar_decoding_keeps_the_row_padding() {
    let mut file = encode(&image(), Compression::None).expect("encodes");
    let body = payload(&file, b"BODY");
    file[body + 1] = 0xA5;
    let planar = decode_planar(&file).expect("decodes");
    assert_eq!(planar.plane(0).expect("plane 0")[1], 0xA5);
}

#[test]
fn other_chunks_are_dropped() {
    let file = encode(&image(), Compression::None).expect("encodes");
    let more = with_chunk(&file, b"CRNG", &[0; 8]);
    let more = with_chunk(&more, b"ANNO", b"by hand!");
    assert_eq!(write_back(&more), file);
}
