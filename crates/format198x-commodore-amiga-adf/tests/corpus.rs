//! Replacing a file on a real disk leaves the rest of the disk alone.
//!
//! Point `FORMAT198X_ADF_CORPUS_DIR` at a directory of `.adf` files; its
//! subdirectories are searched too. On a copy of each sound AmigaDOS disk, the
//! test replaces the first, middle and last file in turn. The new file must
//! read back, the disk must stay sound, and every other file and directory
//! must keep its contents, protection bits, comment and date. Disks the crate
//! refuses, or finds faults on before any change, are counted.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use format198x_commodore_amiga_adf::{Disk, DiskMut, EntryKind, Error};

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

/// A file or directory: its path, its contents (`None` for a directory), and
/// the protection, comment and date fields of its header block.
type Item = (String, Option<Vec<u8>>, Vec<u8>);

fn items(disk: &Disk<'_>) -> Result<Vec<Item>, Error> {
    let mut items = Vec::new();
    let mut dirs = vec![String::new()];
    while let Some(dir) = dirs.pop() {
        for entry in disk.list(&dir)? {
            let path = if dir.is_empty() {
                entry.name
            } else {
                format!("{dir}/{}", entry.name)
            };
            let provenance = disk.inspect(&path)?;
            let header = provenance.components.last().expect("a component");
            let block = disk.image().block(header.header_block)?;
            let metadata = [&block[320..420], &block[420..432]].concat();
            let contents = match entry.kind {
                EntryKind::File => Some(disk.read(&path)?),
                EntryKind::Directory => {
                    dirs.push(path.clone());
                    None
                }
            };
            items.push((path, contents, metadata));
        }
    }
    items.sort();
    Ok(items)
}

#[test]
#[ignore = "FIXTURE: set FORMAT198X_ADF_CORPUS_DIR to a directory of real disks"]
fn replacing_a_file_on_a_real_disk_leaves_the_rest_alone() {
    let Ok(dir) = env::var("FORMAT198X_ADF_CORPUS_DIR") else {
        panic!("set FORMAT198X_ADF_CORPUS_DIR");
    };
    let (mut checked, mut replaced, mut refused, mut faulty) = (0, 0, 0, 0);
    for path in files(Path::new(&dir), &["adf"]) {
        let image = fs::read(&path).expect("read disk");
        let disk = match Disk::open(&image) {
            Ok(disk) => disk,
            Err(error) => {
                println!("refused: {}: {error}", path.display());
                refused += 1;
                continue;
            }
        };
        let report = disk.check();
        let before = match items(&disk) {
            Ok(items) if report.is_sound() => items,
            _ => {
                println!("faulty: {}: {}", path.display(), report.problems.len());
                faulty += 1;
                continue;
            }
        };
        let names: Vec<&Item> = before.iter().filter(|item| item.1.is_some()).collect();
        if names.is_empty() {
            println!("no files: {}", path.display());
            continue;
        }
        let mut picks = vec![0, names.len() / 2, names.len() - 1];
        picks.dedup();
        for pick in picks {
            let (name, contents, _) = names[pick];
            let new: Vec<u8> = contents.iter().flatten().map(|byte| !byte).collect();
            let mut changed = image.clone();
            let result =
                DiskMut::open(&mut changed).and_then(|mut disk| disk.write_file(name, &new));
            // The writer takes ASCII names only, and must then change nothing.
            if matches!(result, Err(Error::InvalidName { .. })) && !name.is_ascii() {
                assert!(changed == image, "{}: {name}", path.display());
                println!("name refused: {}: {name}", path.display());
                continue;
            }
            result.unwrap_or_else(|error| panic!("{}: {name}: {error}", path.display()));
            let disk = Disk::open(&changed).expect("opens");
            let report = disk.check();
            assert!(report.is_sound(), "{}: {name}: {report}", path.display());
            let after = items(&disk).expect("reads");
            assert_eq!(after.len(), before.len(), "{}: {name}", path.display());
            for (old, now) in before.iter().zip(&after) {
                if &old.0 == name {
                    assert!(now.1.as_ref() == Some(&new), "{}: {name}", path.display());
                } else {
                    assert!(old == now, "{}: {name} changed {}", path.display(), old.0);
                }
            }
            replaced += 1;
        }
        checked += 1;
    }
    println!("disks={checked} replacements={replaced} refused={refused} faulty={faulty}");
    assert!(checked > 0, "no sound disk was read");
}
