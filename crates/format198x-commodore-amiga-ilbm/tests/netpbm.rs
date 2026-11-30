//! Netpbm cross-checks for the ILBM codec, in both directions:
//!
//! 1. `ppmtoilbm` output decoded by **our decoder** (their encoder, our
//!    decoder).
//! 2. **Our encoder's** output decoded by `ilbmtoppm` (our encoder, their
//!    decoder — the direction that guards the product).
//!
//! Diffs are on the **decoded pixel form**, not raw bytes, because packers
//! legitimately differ in ByteRun1 break-even choices.
//!
//! The netpbm tools are validation-time dependencies only: these tests are
//! `#[ignore]`d and skip gracefully (eprintln + return) when the tools are
//! not on PATH. Run them directly with
//! `cargo test -p format198x-commodore-amiga-ilbm -- --ignored`, or use
//! `scripts/check-reference.py --crate commodore-amiga-ilbm` for an evidence record.

use std::path::PathBuf;
use std::process::{Command, Output};

use format198x_commodore_amiga_ilbm::{self as ilbm, Compression, Ilbm};

/// Run the reference tool, keeping its exact input when the evidence runner
/// supplies a directory. An explicitly required tool must actually start.
fn run_reference(tool: &str, name: &str, bytes: &[u8]) -> Option<Output> {
    let evidence = std::env::var_os("FORMAT198X_REFERENCE_EVIDENCE_DIR").map(PathBuf::from);
    let input = evidence.as_ref().map_or_else(
        || {
            std::env::temp_dir().join(format!(
                "format198x-commodore-amiga-ilbm-netpbm-{}-{name}",
                std::process::id()
            ))
        },
        |directory| directory.join(name),
    );
    std::fs::write(&input, bytes).expect("write reference tool input");
    let result = Command::new(tool).arg(&input).output();
    if evidence.is_none() {
        let _ = std::fs::remove_file(&input);
    }
    match result {
        Ok(output) => Some(output),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound && evidence.is_none() => {
            eprintln!("{tool} not on PATH; skipping the netpbm cross-check");
            None
        }
        Err(err) => panic!("cannot run required reference tool {tool}: {err}"),
    }
}

/// Minimal binary PPM (P6, maxval 255) parser: returns (width, height,
/// RGB triples).
#[allow(clippy::unwrap_used)] // test-only parser; panics are the failure signal
fn parse_ppm(bytes: &[u8]) -> (usize, usize, Vec<[u8; 3]>) {
    assert_eq!(&bytes[0..2], b"P6", "expected a raw PPM");
    let mut pos = 2;
    let mut fields = [0usize; 3];
    for field in &mut fields {
        // Skip whitespace and comments.
        loop {
            match bytes[pos] {
                b'#' => {
                    while bytes[pos] != b'\n' {
                        pos += 1;
                    }
                }
                b' ' | b'\t' | b'\r' | b'\n' => pos += 1,
                _ => break,
            }
        }
        let mut value = 0usize;
        while bytes[pos].is_ascii_digit() {
            value = value * 10 + usize::from(bytes[pos] - b'0');
            pos += 1;
        }
        *field = value;
    }
    let [width, height, maxval] = fields;
    assert_eq!(maxval, 255, "test PPMs use maxval 255");
    pos += 1; // single whitespace byte after maxval
    let data = &bytes[pos..pos + width * height * 3];
    let pixels = data.as_chunks::<3>().0.to_vec();
    (width, height, pixels)
}

/// Serialise a binary PPM (P6, maxval 255).
fn write_ppm(width: usize, height: usize, pixels: &[[u8; 3]]) -> Vec<u8> {
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    for rgb in pixels {
        out.extend_from_slice(rgb);
    }
    out
}

/// Expand a decoded ILBM to RGB via its palette.
fn ilbm_to_rgb(image: &Ilbm) -> Vec<[u8; 3]> {
    image
        .pixels
        .iter()
        .map(|&i| {
            *image
                .palette
                .get(usize::from(i))
                .unwrap_or_else(|| panic!("pixel index {i} outside palette"))
        })
        .collect()
}

/// The shared test image: 16x4, four colours. Palette values keep nonzero
/// low nibbles so ilbmtoppm's 4-bit-CMAP heuristic never rescales them.
fn test_image() -> Ilbm {
    let palette = vec![
        [0x00, 0x00, 0x00],
        [0xFF, 0x00, 0x7F],
        [0x12, 0x34, 0x56],
        [0xC3, 0x9A, 0x44],
    ];
    let pixels = (0..16 * 4).map(|i| ((i + i / 16) % 4) as u8).collect();
    Ilbm {
        width: 16,
        height: 4,
        n_planes: 2,
        palette,
        pixels,
        camg: 0,
        x_aspect: 10,
        y_aspect: 11,
    }
}

/// Direction 1: their encoder, our decoder.
#[test]
#[ignore = "needs netpbm on PATH; validation-time dependency only"]
fn ppmtoilbm_output_decodes_with_our_decoder() {
    let reference = test_image();
    let rgb = ilbm_to_rgb(&reference);
    let Some(output) = run_reference("ppmtoilbm", "in.ppm", &write_ppm(16, 4, &rgb)) else {
        return;
    };
    assert!(
        output.status.success(),
        "ppmtoilbm failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let decoded = ilbm::decode(&output.stdout).expect("our decoder reads ppmtoilbm output");
    assert_eq!(usize::from(decoded.width), 16);
    assert_eq!(usize::from(decoded.height), 4);
    assert_eq!(
        ilbm_to_rgb(&decoded),
        rgb,
        "pixel RGB must survive ppmtoilbm -> our decoder"
    );
}

/// Direction 2: our encoder, their decoder — the direction that guards the
/// product.
#[test]
#[ignore = "needs netpbm on PATH; validation-time dependency only"]
fn ilbmtoppm_reads_our_encoder_output() {
    let image = test_image();
    let expected_rgb = ilbm_to_rgb(&image);

    for (label, compression) in [
        ("uncompressed", Compression::None),
        ("byterun1", Compression::ByteRun1),
    ] {
        let bytes = ilbm::encode(&image, compression).expect("encode");
        let Some(output) = run_reference("ilbmtoppm", &format!("out-{label}.iff"), &bytes) else {
            return;
        };
        assert!(
            output.status.success(),
            "ilbmtoppm failed on {label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let (width, height, pixels) = parse_ppm(&output.stdout);
        assert_eq!((width, height), (16, 4), "{label}: dimensions");
        assert_eq!(
            pixels, expected_rgb,
            "{label}: pixel RGB must survive our encoder -> ilbmtoppm"
        );
    }
}
