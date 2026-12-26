//! Netpbm, an independent reader, sees the same pictures.
//!
//! `scripts/check-reference.py` runs this over files the test writes, and
//! `scripts/check-corpus.py` over real ones. A variable such as `PI1TOPPM`
//! names a command that isn't on the path.

use format198x_atari_st_degas::{Degas, Resolution, SCREEN_LEN, decode};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The pixels in a binary PPM or PBM, as red, green and blue from 0 to 7.
fn read_pnm(bytes: &[u8]) -> (usize, usize, Vec<[u8; 3]>) {
    let bitmap = bytes.starts_with(b"P4");
    assert!(bitmap || bytes.starts_with(b"P6"), "a binary PPM or PBM");
    let (mut at, mut numbers) = (2, Vec::new());
    while numbers.len() < if bitmap { 2 } else { 3 } {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let end = at
            + bytes[at..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
        let number = std::str::from_utf8(&bytes[at..end]).expect("digits");
        numbers.push(number.parse::<usize>().expect("a number"));
        at = end;
    }
    let (width, height, data) = (numbers[0], numbers[1], &bytes[at + 1..]);
    let pixels = if bitmap {
        // In a PBM, 1 is black.
        (0..width * height)
            .map(|i| [7 * (1 - (data[i / 8] >> (7 - i % 8) & 1)); 3])
            .collect()
    } else {
        assert_eq!(numbers[2], 7, "three bits a colour");
        data.as_chunks().0.to_vec()
    };
    (width, height, pixels)
}

fn netpbm(tool: &str, path: &Path) -> Result<(usize, usize, Vec<[u8; 3]>), String> {
    let command = std::env::var(tool.to_uppercase()).unwrap_or_else(|_| tool.into());
    let output = Command::new(command).arg(path).output();
    let output = output.map_err(|e| format!("{tool}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{tool} refuses it"));
    }
    Ok(read_pnm(&output.stdout))
}

/// What was compared. Netpbm has no reader for the medium mode, or for
/// compressed high-resolution pictures.
fn compare(picture: &Degas, path: &Path) -> Result<String, String> {
    let kind = format!(
        "{:?}{}",
        picture.resolution,
        if picture.compressed {
            ", compressed"
        } else {
            ""
        }
    );
    let tool = match (picture.resolution, picture.compressed) {
        (Resolution::Low, false) => "pi1toppm",
        (Resolution::Low, true) => "pc1toppm",
        (Resolution::High, false) => "pi3topbm",
        _ => return Ok(format!("{kind}: read, and not compared")),
    };
    let ours: Vec<[u8; 3]> = if picture.resolution == Resolution::High {
        let pixels = picture.pixels();
        let white = if picture.palette[0] & 1 == 1 { 0 } else { 1 };
        pixels
            .iter()
            .map(|&pixel| [if pixel == white { 7 } else { 0 }; 3])
            .collect()
    } else {
        picture
            .pixels()
            .into_iter()
            .map(|register| {
                let word = picture.palette[usize::from(register)];
                [8, 4, 0].map(|shift| (word >> shift & 7) as u8)
            })
            .collect()
    };
    let size = (picture.resolution.width(), picture.resolution.height());
    let (width, height, theirs) = netpbm(tool, path)?;
    if (width, height) != size || theirs != ours {
        return Err(format!("{tool} sees another picture"));
    }
    Ok(format!("{kind}: matches {tool}"))
}

#[test]
#[ignore = "needs Netpbm's pi1toppm, pc1toppm and pi3topbm commands"]
fn netpbm_reads_the_same_pictures() {
    let screen: Vec<u8> = (0..SCREEN_LEN)
        .map(|i| (i * i / 7 + i / 160) as u8)
        .collect();
    let folder = std::env::temp_dir().join(format!("format198x-degas-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a scratch folder");
    for mode in [0, 2, 0x8000_u16] {
        let palette = (0..16_u16).map(|i| (i & 7) << 8 | (i >> 1) << 4 | (7 - i / 2));
        let mut file: Vec<u8> = std::iter::once(mode)
            .chain(palette)
            .flat_map(u16::to_be_bytes)
            .collect();
        if mode == 0x8000 {
            // Whatever the bytes, they make a line in every plane: a run, then
            // the rest as they are.
            for row in screen.chunks(36) {
                file.extend([253, row[0], 35]);
                file.extend(row);
                file.resize(file.len() + 36 - row.len(), 0);
                if file.len() >= 34 + 800 * 39 {
                    break;
                }
            }
        } else {
            file.extend(&screen);
        }
        let path = folder.join(format!("{mode:04X}"));
        std::fs::write(&path, &file).expect("writes");
        let picture = decode(&file).expect("reads");
        let result = compare(&picture, &path).expect("matches");
        assert!(result.contains("matches"), "{result}");
    }
    std::fs::remove_dir_all(&folder).expect("tidies up");
}

/// Real pictures are never committed, so this runs only where they are.
#[test]
#[ignore = "needs real pictures in FORMAT198X_DEGAS_CORPUS, and Netpbm"]
fn real_pictures_match_netpbm() {
    let directory = std::env::var("FORMAT198X_DEGAS_CORPUS").expect("FORMAT198X_DEGAS_CORPUS");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the corpus opens")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default();
            let extension = extension.to_ascii_lowercase();
            matches!(
                extension.as_str(),
                "pi1" | "pi2" | "pi3" | "pc1" | "pc2" | "pc3"
            )
        })
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "the corpus is empty");
    let next = AtomicUsize::new(0);
    let results = Mutex::new((BTreeMap::<String, usize>::new(), Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().min(6)) {
            scope.spawn(|| {
                while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let bytes = std::fs::read(path).expect("reads");
                    let result = match decode(&bytes) {
                        Ok(picture) => compare(&picture, path),
                        Err(error) => Ok(format!("refused: {error}")),
                    };
                    let mut results = results.lock().expect("no panics");
                    match result {
                        Ok(kind) => *results.0.entry(kind).or_default() += 1,
                        Err(error) => results.1.push(format!("{}: {error}", path.display())),
                    }
                }
            });
        }
    });
    let (seen, failures) = results.into_inner().expect("no panics");
    println!(
        "pictures: {}, not matching: {}",
        paths.len(),
        failures.len()
    );
    for (kind, count) in seen {
        println!("  {count} {kind}");
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
