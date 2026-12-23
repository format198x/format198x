//! International-mode volumes (`DOS\2`, `DOS\3`) fold Latin-1 letters when
//! matching names (#113). Workbench 3.0's disks are `DOS\3`.
//!
//! Hash slots come from amitools 0.10.0 (`FileName(FSString(name),
//! is_intl=...).hash()`), not from this crate.

use super::latin1_names::{latin1, rename_on_disk, stand_in};
use crate::layout::{boot_checksum, fold, name_hash, put_u32};
use crate::{DD, Disk, DiskMut, Error, FileSystem, Volume};

/// `(Latin-1 bytes, amitools hash slot on an international volume)`.
const DEMO_DIR: (&[u8], usize) = (b"\xa91990 Demo", 47); // "©1990 Demo"
const CAFE: (&[u8], usize) = (b"Caf\xe9", 3); // "Café": slot 35 when not international
const AEGIR: (&[u8], usize) = (b"\xc6gir", 48); // "Ægir"

pub(super) fn set_dos_type(image: &mut [u8], dos_type: u8) {
    image[3] = dos_type;
    put_u32(image, 4, 0);
    let sum = boot_checksum(&image[..1024]);
    put_u32(image, 4, sum);
}

/// A `DOS\2` or `DOS\3` volume holding `©1990 Demo/Café` and `©1990 Demo/Ægir`,
/// each in the slot an international volume hashes it to.
fn international_disk(fs: FileSystem) -> Vec<u8> {
    let dir = stand_in(DEMO_DIR.0);
    let mut vol = Volume::new("Intl", fs);
    vol.add_file(&format!("{dir}/{}", stand_in(CAFE.0)), b"text")
        .unwrap();
    vol.add_file(&format!("{dir}/{}", stand_in(AEGIR.0)), b"anim")
        .unwrap();
    let mut image = vol.build().unwrap();
    set_dos_type(&mut image, if fs == FileSystem::Ofs { 2 } else { 3 });
    let dir = rename_on_disk(&mut image, DD.root_block(), DEMO_DIR);
    rename_on_disk(&mut image, dir, CAFE);
    rename_on_disk(&mut image, dir, AEGIR);
    image
}

#[test]
fn name_hash_matches_amitools_with_and_without_international_mode() {
    for (name, plain, international) in [
        ("Café", 35, 3),
        ("CAFÉ", 3, 3),
        ("æGIR", 0, 48),
        ("Ægir", 48, 48),
        ("÷10", 43, 43),  // 0xF7 is not a letter
        ("ÿber", 28, 28), // 0xFF has no Latin-1 capital
    ] {
        assert_eq!(name_hash(name, false), plain, "{name} plain");
        assert_eq!(name_hash(name, true), international, "{name} international");
    }
}

#[test]
fn fold_changes_latin1_letters_only_in_international_mode() {
    assert_eq!(fold('é', true), 'É');
    assert_eq!(fold('é', false), 'é');
    assert_eq!(fold('a', false), 'A');
    for unchanged in ['÷', 'ÿ', 'ß', '©', 'É'] {
        assert_eq!(fold(unchanged, true), unchanged, "{unchanged}");
    }
}

#[test]
fn reads_an_international_volume_ignoring_latin1_case() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let image = international_disk(fs);
        let disk = Disk::open(&image).unwrap();
        assert!(disk.is_international());
        assert_eq!(disk.filesystem(), fs);
        disk.verify().unwrap();
        assert!(disk.check().is_sound(), "{}", disk.check());

        let mut names: Vec<String> = disk
            .list("©1990 Demo")
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        assert_eq!(names, [latin1(CAFE.0), latin1(AEGIR.0)]);

        assert_eq!(disk.read("©1990 DEMO/CAFÉ").unwrap(), b"text");
        assert_eq!(disk.read("©1990 demo/æGIR").unwrap(), b"anim");
        let stored = disk.inspect("©1990 demo/cafÉ").unwrap();
        assert_eq!(stored.components[1].stored_name, "Café");
    }
}

#[test]
fn editing_an_international_volume_keeps_it_international() {
    let mut image = international_disk(FileSystem::Ffs);
    let mut disk = DiskMut::open(&mut image).unwrap();
    disk.write_file("s/startup-sequence", b"echo hi\n").unwrap();
    disk.delete("s/startup-sequence").unwrap();
    disk.write_file("readme", b"new").unwrap();
    assert_eq!(&image[..4], b"DOS\x03");

    let disk = Disk::open(&image).unwrap();
    assert!(disk.is_international());
    disk.verify().unwrap();
    assert_eq!(disk.read("README").unwrap(), b"new");
    assert_eq!(disk.read("©1990 Demo/CAFÉ").unwrap(), b"text");
}

#[test]
fn other_dos_types_are_unsupported_not_corrupt() {
    let mut image = Volume::new("Other", FileSystem::Ffs).build().unwrap();
    for dos_type in 4..=7 {
        set_dos_type(&mut image, dos_type);
        assert!(
            matches!(Disk::open(&image), Err(Error::UnsupportedFilesystem { dos_type: t }) if t == dos_type),
            "DOS\\{dos_type}"
        );
    }
}

/// Opens and reads every file on Commodore's Workbench 3.0 Workbench disk,
/// which is `DOS\3`. Ignored because the disk is real media this repository
/// never commits; `scripts/check-corpus.py --check wb30` runs it for evidence.
///
/// ```text
/// FORMAT198X_WB30_ADF_FIXTURE="/path/to/Workbench v3.0 ... (Disk 2 of 6)(Workbench)[!].adf" \
///     cargo test -p format198x-commodore-amiga-adf --lib -- --ignored
/// ```
#[test]
#[ignore = "needs the Workbench 3.0 ADF; set FORMAT198X_WB30_ADF_FIXTURE"]
fn reads_every_file_on_the_workbench_3_0_disk() {
    let Ok(path) = std::env::var("FORMAT198X_WB30_ADF_FIXTURE") else {
        assert!(
            std::env::var_os("FORMAT198X_REQUIRE_FIXTURES").is_none(),
            "FORMAT198X_WB30_ADF_FIXTURE is not set, but fixtures are required"
        );
        eprintln!("skipping: FORMAT198X_WB30_ADF_FIXTURE not set");
        return;
    };
    let image = std::fs::read(&path).expect("read the ADF fixture");
    let disk = Disk::open(&image).expect("open the Workbench 3.0 disk");
    assert!(disk.is_international(), "Workbench 3.0 disks are DOS\\3");
    disk.verify().expect("verify");

    let (mut files, mut bytes) = (0usize, 0usize);
    let mut dirs = vec![String::new()];
    while let Some(dir) = dirs.pop() {
        for entry in disk.list(&dir).expect("list") {
            let path = if dir.is_empty() {
                entry.name.clone()
            } else {
                format!("{dir}/{}", entry.name)
            };
            match entry.kind {
                crate::EntryKind::Directory => dirs.push(path),
                _ => {
                    let data = disk
                        .read(&path)
                        .unwrap_or_else(|e| panic!("read {path}: {e}"));
                    assert_eq!(data.len(), entry.size as usize, "{path}");
                    files += 1;
                    bytes += data.len();
                }
            }
        }
    }
    eprintln!("{files} files, {bytes} bytes read back");
    assert!(files > 0, "the disk listed no files");
}
