//! Netpbm, an independent reader, sees the same pictures.
//!
//! `scripts/check-reference.py` runs this over files the test writes, and
//! `scripts/check-corpus.py` over real ones. `NEOTOPPM` names the
//! command if it isn't on the path.

use format198x_atari_st_neochrome::{FILE_LEN, Neochrome, Resolution, decode};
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

/// What was compared. Netpbm reads low resolution only.
fn compare(picture: &Neochrome, path: &Path) -> Result<String, String> {
    if picture.resolution != Resolution::Low {
        return Ok(format!("{:?}: read, and not compared", picture.resolution));
    }
    let ours: Vec<[u8; 3]> = picture
        .pixels()
        .into_iter()
        .map(|register| {
            let word = picture.palette[usize::from(register)];
            [8, 4, 0].map(|shift| (word >> shift & 7) as u8)
        })
        .collect();
    let (width, height, theirs) = netpbm("neotoppm", path)?;
    if (width, height) != (320, 200) || theirs != ours {
        return Err("neotoppm sees another picture".into());
    }
    let cycle = if picture.cycle.is_some() {
        ", with a cycle"
    } else {
        ""
    };
    Ok(format!("Low{cycle}: matches neotoppm"))
}

#[test]
#[ignore = "needs Netpbm's neotoppm command"]
fn netpbm_reads_the_same_picture() {
    let mut file: Vec<u8> = (0..FILE_LEN).map(|i| (i * i / 7 + i / 160) as u8).collect();
    file[..4].fill(0);
    let path = std::env::temp_dir().join(format!("format198x-neo-{}.neo", std::process::id()));
    std::fs::write(&path, &file).expect("writes");
    let result = compare(&decode(&file).expect("reads"), &path).expect("matches");
    assert!(result.contains("matches"), "{result}");
    std::fs::remove_file(&path).expect("tidies up");
}

/// Real pictures are never committed, so this runs only where they are.
#[test]
#[ignore = "needs real pictures in FORMAT198X_NEOCHROME_CORPUS, and Netpbm"]
fn real_pictures_match_netpbm() {
    let directory =
        std::env::var("FORMAT198X_NEOCHROME_CORPUS").expect("FORMAT198X_NEOCHROME_CORPUS");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the corpus opens")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default();
            extension.eq_ignore_ascii_case("neo")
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
