//! Real archives, compared with Lhasa, an independent LHA reader.
//!
//! Real archives are never committed, so this runs only where they are:
//! `FORMAT198X_LHA_CORPUS` names a directory of `.lha` and `.lzh` files, and
//! `LHA` names Lhasa's command if it isn't on the path as `lha`.

use format198x_lha::{Archive, Method};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The files unpacked by method and level, or what went wrong.
fn compare(path: &Path, lha: &str) -> Result<BTreeMap<String, usize>, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let archive = Archive::parse(&data).map_err(|e| e.to_string())?;
    let mut seen = BTreeMap::new();
    let mut ours = Vec::new();
    for member in &archive.members {
        let name = String::from_utf8_lossy(&member.path).into_owned();
        let file = member.unpack(1 << 30).map_err(|e| format!("{name}: {e}"))?;
        if member.safe_path().is_none() {
            return Err(format!("{name}: refused as unsafe"));
        }
        ours.extend(file);
        let kind = format!("{} level {}", member.method, member.level);
        *seen.entry(kind).or_default() += 1;
        if member.method != Method::Folder && member.crc.is_none() {
            return Err(format!("{name}: has no CRC"));
        }
    }
    // Quiet printing gives every file's contents, one after another.
    let theirs = Command::new(lha)
        .arg("pq2")
        .arg(path)
        .output()
        .map_err(|e| format!("{lha}: {e}"))?;
    if !theirs.status.success() {
        return Err("Lhasa refuses it".into());
    }
    if theirs.stdout != ours {
        return Err(format!(
            "Lhasa unpacks {} bytes, and we unpack {} that differ",
            theirs.stdout.len(),
            ours.len()
        ));
    }
    Ok(seen)
}

#[test]
#[ignore = "needs real archives in FORMAT198X_LHA_CORPUS, and Lhasa"]
fn real_archives_unpack_as_lhasa_unpacks_them() {
    let directory = std::env::var("FORMAT198X_LHA_CORPUS").expect("FORMAT198X_LHA_CORPUS");
    let lha = std::env::var("LHA").unwrap_or_else(|_| "lha".into());
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("the corpus opens")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lha") || e.eq_ignore_ascii_case("lzh"))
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
                    let result = compare(path, &lha);
                    let mut results = results.lock().expect("no panics");
                    match result {
                        Ok(seen) => {
                            for (kind, count) in seen {
                                *results.0.entry(kind).or_default() += count;
                            }
                        }
                        Err(error) => results.1.push(format!("{}: {error}", path.display())),
                    }
                }
            });
        }
    });
    let (seen, failures) = results.into_inner().expect("no panics");
    println!(
        "archives: {}, not matching: {}",
        paths.len(),
        failures.len()
    );
    for (kind, count) in seen {
        println!("{kind}: {count}");
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
