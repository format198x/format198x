//! What reading an ADF, or changing one file on it, preserves, for
//! `docs/preservation.md`.

use format198x_commodore_amiga_adf::{Disk, DiskMut, FileSystem, Image, Volume};

const BLOCK: usize = 512;
// File header fields, from the end of the block.
const PROTECTION: usize = BLOCK - 192;
const COMMENT: usize = BLOCK - 184;
const DATE: usize = BLOCK - 92;

/// Two files, each given protection bits, a comment and a date.
fn disk(fs: FileSystem) -> Vec<u8> {
    let mut volume = Volume::new("KEEP", fs);
    volume.add_file("edit", b"before").expect("adds");
    volume.add_file("keep", &[7; 3000]).expect("adds");
    let mut image = volume.build().expect("builds");
    for path in ["edit", "keep"] {
        let at = header(&image, path) * BLOCK;
        let block = &mut image[at..at + BLOCK];
        block[PROTECTION + 3] = 0x05;
        block[COMMENT..COMMENT + 5].copy_from_slice(b"\x04note");
        block[DATE + 3] = 42;
        block[20..24].fill(0);
        let sum = block.as_chunks::<4>().0.iter().fold(0u32, |sum, word| {
            sum.wrapping_add(u32::from_be_bytes(*word))
        });
        block[20..24].copy_from_slice(&sum.wrapping_neg().to_be_bytes());
    }
    Disk::open(&image).expect("opens").verify().expect("sound");
    image
}

fn header(image: &[u8], path: &str) -> usize {
    let found = Disk::open(image).expect("opens").inspect(path);
    found.expect("exists").components[0].header_block as usize
}

fn header_bytes<'a>(image: &'a [u8], path: &str) -> &'a [u8] {
    &image[header(image, path) * BLOCK..][..BLOCK]
}

#[test]
fn opening_a_disk_changes_nothing() {
    let image = disk(FileSystem::Ofs);
    let mut opened = image.clone();
    DiskMut::open(&mut opened).expect("opens");
    assert!(opened == image);
    assert!(Image::open(&image).expect("opens").bytes() == image);
}

#[test]
fn replacing_a_file_leaves_the_others_alone() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let before = disk(fs);
        let mut after = before.clone();
        DiskMut::open(&mut after)
            .expect("opens")
            .write_file("edit", b"after")
            .expect("writes");
        assert!(header_bytes(&after, "keep") == header_bytes(&before, "keep"));
        let after = Disk::open(&after).expect("opens");
        after.verify().expect("sound");
        assert_eq!(after.read("keep").expect("reads"), [7; 3000]);
        assert_eq!(after.read("edit").expect("reads"), b"after");
    }
}

/// A replaced file is a new file: its old protection bits, comment and date go.
#[test]
fn replacing_a_file_drops_its_metadata() {
    let mut image = disk(FileSystem::Ofs);
    DiskMut::open(&mut image)
        .expect("opens")
        .write_file("edit", b"after")
        .expect("writes");
    let header = header_bytes(&image, "edit");
    assert_eq!(header[PROTECTION..PROTECTION + 4], [0; 4]);
    assert_eq!(header[COMMENT..COMMENT + 5], [0; 5]);
    assert_eq!(header[DATE..DATE + 4], [0; 4]);
}
