//! AmigaDOS names are ISO-8859-1. Scene disks use the high half freely (`ß`,
//! accented letters, `©`). The reading tests build a volume with ASCII stand-ins
//! and then rewrite the names on disk the way AmigaDOS would have stored them,
//! so they do not rest on the writer. The writing tests compare with those disks.
//!
//! The hash slots are not computed with this crate's `name_hash`: they come
//! from amitools 0.10.0 (`FileName(FSString(name)).hash()`, non-international),
//! so a wrong hash here cannot agree with itself.

use super::block;
use crate::layout::{BSIZE, block_mut, checksum, put_u32, read_u32};
use crate::{DD, Disk, DiskMut, Error, FileSystem, Volume, master_fs};

/// `(Latin-1 bytes, amitools hash slot on a DOS\0/DOS\1 volume)`.
const DEMO_DIR: (&[u8], usize) = (b"\xa91990 Demo", 47); // "©1990 Demo"
const STRASSE: (&[u8], usize) = (b"Stra\xdfe", 28); // "Straße"
const CAFE: (&[u8], usize) = (b"Caf\xe9", 35); // "Café"; slot 3 when international

/// An ASCII stand-in: each high byte becomes `x`.
pub(super) fn stand_in(latin1: &[u8]) -> String {
    latin1
        .iter()
        .map(|&b| if b.is_ascii() { char::from(b) } else { 'x' })
        .collect()
}

pub(super) fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

fn reseal(image: &mut [u8], blk: u32) {
    let sum = checksum(block(image, blk), 20);
    put_u32(block_mut(image, blk), 20, sum);
}

/// Rename the only entry in `parent`'s hash table slot for `stand_in(name)` to
/// `name`, moving it to `slot`. Returns the entry's header block.
pub(super) fn rename_on_disk(image: &mut [u8], parent: u32, (name, slot): (&[u8], usize)) -> u32 {
    let ascii = stand_in(name);
    let table = (0..72)
        .map(|s| read_u32(block(image, parent), 24 + 4 * s))
        .collect::<Vec<_>>();
    let (old_slot, header) = table
        .iter()
        .enumerate()
        .find(|&(_, &blk)| {
            blk != 0 && {
                let b = block(image, blk);
                let len = b[BSIZE - 80] as usize;
                &b[BSIZE - 79..BSIZE - 79 + len] == ascii.as_bytes()
            }
        })
        .map(|(s, &blk)| (s, blk))
        .expect("stand-in heads its hash chain");
    assert_eq!(read_u32(block(image, header), BSIZE - 16), 0, "no chain");
    assert_eq!(table[slot], 0, "target slot {slot} is free");

    let b = block_mut(image, header);
    b[BSIZE - 79..BSIZE - 79 + name.len()].copy_from_slice(name);
    reseal(image, header);
    put_u32(block_mut(image, parent), 24 + 4 * old_slot, 0);
    put_u32(block_mut(image, parent), 24 + 4 * slot, header);
    reseal(image, parent);
    header
}

fn scene_disk(fs: FileSystem) -> Vec<u8> {
    let dir = stand_in(DEMO_DIR.0);
    let mut vol = Volume::new("Scene", fs);
    vol.add_file(&format!("{dir}/{}", stand_in(STRASSE.0)), b"anim")
        .unwrap();
    vol.add_file(&format!("{dir}/{}", stand_in(CAFE.0)), b"text")
        .unwrap();
    let mut image = vol.build().unwrap();
    let root = DD.root_block();
    let dir = rename_on_disk(&mut image, root, DEMO_DIR);
    rename_on_disk(&mut image, dir, STRASSE);
    rename_on_disk(&mut image, dir, CAFE);
    image
}

#[test]
fn every_listed_latin1_name_reads_back() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let image = scene_disk(fs);
        let disk = Disk::open(&image).unwrap();
        disk.verify().unwrap();

        let top = disk.list("").unwrap();
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].name, "©1990 Demo");

        let mut names: Vec<String> = disk
            .list(&top[0].name)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        assert_eq!(names, [latin1(CAFE.0), latin1(STRASSE.0)]);
        assert_eq!(names, ["Café", "Straße"]);

        // The issue's symptom: a name `list` returned must open.
        for name in &names {
            let path = format!("{}/{name}", top[0].name);
            assert!(!disk.read(&path).unwrap().is_empty(), "{path}");
            assert_eq!(
                disk.inspect(&path).unwrap().components[1].stored_name,
                *name
            );
        }
        assert_eq!(disk.read("©1990 Demo/Straße").unwrap(), b"anim");
    }
}

#[test]
fn latin1_names_fold_only_ascii_letters_on_non_international_volumes() {
    let image = scene_disk(FileSystem::Ffs);
    let disk = Disk::open(&image).unwrap();

    // ASCII letters still match in either case; the Latin-1 byte must match.
    assert_eq!(disk.read("©1990 DEMO/STRAßE").unwrap(), b"anim");
    assert_eq!(disk.read("©1990 demo/cAFé").unwrap(), b"text");
    // `É` would match `é` only on an international (DOS\2+) volume.
    assert!(matches!(
        disk.read("©1990 Demo/CAFÉ"),
        Err(Error::NotFound { .. })
    ));
    // A character Latin-1 cannot hold is never on disk.
    assert!(matches!(
        disk.read("©1990 Demo/Caf€"),
        Err(Error::NotFound { .. })
    ));
}

#[test]
fn name_hash_matches_amitools_for_latin1_names() {
    for (name, slot) in [DEMO_DIR, STRASSE, CAFE] {
        assert_eq!(
            crate::layout::name_hash(&latin1(name), false),
            slot,
            "{name:x?}"
        );
    }
}

/// The writer must store what [`scene_disk`] patches in by hand, slot included.
#[test]
fn written_names_match_names_patched_in_by_hand() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let mut vol = Volume::new("Scene", fs);
        vol.add_file("©1990 Demo/Straße", b"anim").unwrap();
        vol.add_file("©1990 Demo/Café", b"text").unwrap();
        assert!(vol.build().unwrap() == scene_disk(fs));
    }
}

/// Every character above ASCII, on plain and international volumes.
#[test]
fn every_latin1_character_can_be_written() {
    for intl in [false, true] {
        for fs in [FileSystem::Ofs, FileSystem::Ffs] {
            let mut image = Volume::new("Señal", fs).build().unwrap();
            if intl {
                // The international types are two above the plain ones.
                let dos_type = image[3] + 2;
                super::international::set_dos_type(&mut image, dos_type);
            }
            assert_eq!(Disk::open(&image).unwrap().is_international(), intl);
            for c in '\u{80}'..='\u{FF}' {
                let name = format!("a{c}b");
                let mut disk = DiskMut::open(&mut image).unwrap();
                disk.write_file(&name, b"first").unwrap();
                disk.write_file(&name, b"again").unwrap();
                let disk = Disk::open(&image).unwrap();
                let list = disk.list("").unwrap();
                assert_eq!(list.len(), 1, "{name:?}");
                assert_eq!(list[0].name, name);
                assert_eq!(disk.read(&name).unwrap(), b"again");
                assert!(disk.check().is_sound(), "{name:?}: {}", disk.check());
                DiskMut::open(&mut image).unwrap().delete(&name).unwrap();
            }
            assert_eq!(Disk::open(&image).unwrap().label(), "Señal");
        }
    }
}

#[test]
fn length_is_counted_in_characters() {
    let longest = "é".repeat(30);
    let mut vol = Volume::new("Names", FileSystem::Ofs);
    vol.add_file(&longest, b"30").unwrap();
    for (name, len) in [("é".repeat(31), 31), ("€".to_owned(), 1)] {
        let error = vol.add_file(&name, b"").err().unwrap();
        assert!(matches!(error, Error::InvalidName { len: l, .. } if l == len));
    }
    // An accent as a character of its own, as macOS can spell a file name.
    assert!(vol.add_file("Espan\u{303}ol", b"").is_err());
    let image = vol.build().unwrap();
    assert_eq!(Disk::open(&image).unwrap().read(&longest).unwrap(), b"30");
}

/// AmigaDOS compares the script's bytes with the name's, so they must match.
#[test]
fn a_startup_sequence_names_the_program_in_latin1() {
    let image = master_fs(b"hunk", "Café", "Disk", FileSystem::Ofs).unwrap();
    let disk = Disk::open(&image).unwrap();
    assert_eq!(disk.read("s/startup-sequence").unwrap(), b"Caf\xe9\n");
    assert_eq!(disk.read("Café").unwrap(), b"hunk");
}
