//! Real ILBM files keep their picture through a decode and encode.
//!
//! Point `FORMAT198X_ILBM_CORPUS_DIR` at a directory of them; its
//! subdirectories are searched too. This file reads the chunks and unpacks the
//! BODY itself, so the crate is not compared with itself. The size, planes,
//! palette, viewmode, pixel aspect and every visible pixel must match. The
//! crate documentation lists what is dropped. Refused files are listed, not
//! judged.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use format198x_commodore_amiga_ilbm::{Compression, decode, encode};

/// Every file under `dir` whose extension is one of `exts`, in any case.
fn files(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).expect("read corpus") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path
                .extension()
                .is_some_and(|ext| exts.iter().any(|e| ext.eq_ignore_ascii_case(e)))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The picture in a file, read without the crate.
#[derive(PartialEq)]
struct Picture {
    /// BMHD width, height, planes and pixel aspect.
    shape: [u8; 7],
    palette: Vec<u8>,
    camg: [u8; 4],
    /// Each row of each plane, with the padding after the last pixel cleared.
    rows: Vec<Vec<u8>>,
}

fn picture(file: &[u8]) -> Option<Picture> {
    let (mut bmhd, mut palette, mut camg, mut body) = (None, Vec::new(), [0; 4], None);
    let form_len = u32::from_be_bytes(file.get(4..8)?.try_into().ok()?) as usize;
    let mut chunks = file.get(12..8 + form_len)?;
    while let Some((head, rest)) = chunks.split_at_checked(8) {
        let len = u32::from_be_bytes(head[4..].try_into().ok()?) as usize;
        let data = rest.get(..len)?;
        match &head[..4] {
            b"BMHD" => bmhd = Some(data),
            b"CMAP" => palette = data.to_vec(),
            b"CAMG" => camg = data.get(..4)?.try_into().ok()?,
            b"BODY" => body = Some(data),
            _ => {}
        }
        chunks = rest.get(len + len % 2..).unwrap_or_default();
    }
    let (bmhd, mut body) = (bmhd?, body?);
    let width = usize::from(u16::from_be_bytes([bmhd[0], bmhd[1]]));
    let height = usize::from(u16::from_be_bytes([bmhd[2], bmhd[3]]));
    let planes = usize::from(bmhd[8]);
    let row_len = width.div_ceil(16) * 2;
    let stored = planes + usize::from(bmhd[9] == 1);
    let mut rows = Vec::new();
    for at in 0..height * stored {
        let mut row = Vec::new();
        while row.len() < row_len {
            if bmhd[10] == 0 {
                row.extend_from_slice(body.get(..row_len)?);
                body = &body[row_len..];
                continue;
            }
            let (&control, rest) = body.split_first()?;
            body = rest;
            match control {
                0..=127 => {
                    let run = usize::from(control) + 1;
                    row.extend_from_slice(body.get(..run)?);
                    body = &body[run..];
                }
                128 => {}
                129.. => {
                    row.resize(row.len() + 257 - usize::from(control), *body.first()?);
                    body = &body[1..];
                }
            }
        }
        if row.len() != row_len {
            return None;
        }
        if at % stored < planes {
            for x in width..row_len * 8 {
                row[x / 8] &= !(0x80 >> (x % 8));
            }
            rows.push(row);
        }
    }
    Some(Picture {
        shape: [
            bmhd[0], bmhd[1], bmhd[2], bmhd[3], bmhd[8], bmhd[14], bmhd[15],
        ],
        palette,
        camg,
        rows,
    })
}

#[test]
#[ignore = "FIXTURE: set FORMAT198X_ILBM_CORPUS_DIR to a directory of real files"]
fn real_pictures_survive() {
    let Ok(dir) = env::var("FORMAT198X_ILBM_CORPUS_DIR") else {
        panic!("set FORMAT198X_ILBM_CORPUS_DIR");
    };
    let (mut checked, mut refused) = (0, 0);
    for path in files(Path::new(&dir), &["iff", "ilbm", "lbm", "ham"]) {
        let bytes = fs::read(&path).expect("read file");
        let image = match decode(&bytes) {
            Ok(image) => image,
            Err(error) => {
                println!(
                    "refused: {}: {error}{}",
                    path.display(),
                    if picture(&bytes).is_some() {
                        " (but this test can read it)"
                    } else {
                        ""
                    }
                );
                refused += 1;
                continue;
            }
        };
        let before = picture(&bytes)
            .unwrap_or_else(|| panic!("{}: only the crate reads this", path.display()));
        for compression in [Compression::None, Compression::ByteRun1] {
            let written = encode(&image, compression).expect("encodes");
            assert!(
                picture(&written).is_some_and(|after| after == before),
                "{} changed with {compression:?}",
                path.display()
            );
        }
        checked += 1;
    }
    println!("checked={checked} refused={refused}");
    assert!(checked > 0, "no file was read");
}
