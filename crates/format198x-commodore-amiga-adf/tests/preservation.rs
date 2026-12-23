//! What reading an ADF, or changing one file on it, preserves, for
//! `docs/preservation.md`.

use format198x_commodore_amiga_adf::{
    DD, DD_82, Disk, DiskMut, Error, FileSystem, Image, ImageMut, Volume,
};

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

const ROOT: usize = 880;

/// Set a word of a block, then its checksum at `sum`.
fn set_word(image: &mut [u8], block: usize, at: usize, word: u32, sum: usize) {
    let block = &mut image[block * BLOCK..][..BLOCK];
    block[at..at + 4].copy_from_slice(&word.to_be_bytes());
    block[sum..sum + 4].fill(0);
    let total = block.as_chunks::<4>().0.iter().fold(0u32, |sum, word| {
        sum.wrapping_add(u32::from_be_bytes(*word))
    });
    block[sum..sum + 4].copy_from_slice(&total.wrapping_neg().to_be_bytes());
}

/// The bitmap can be anywhere: Workbench 1.3's is block 1360. The block after
/// the root is then an ordinary one, which a file may own.
#[test]
fn the_bitmap_is_where_the_root_block_says() {
    const MOVED: usize = 1360;
    let mut image = disk(FileSystem::Ofs);
    image.copy_within((ROOT + 1) * BLOCK..(ROOT + 2) * BLOCK, MOVED * BLOCK);
    image[(ROOT + 1) * BLOCK..(ROOT + 2) * BLOCK].fill(0);
    set_word(&mut image, ROOT, BLOCK - 196, MOVED as u32, 20);
    // In the map, block n is bit n - 2 of the words after the checksum.
    for (block, free) in [(ROOT + 1, true), (MOVED, false)] {
        let (word, bit) = ((block - 2) / 32, (block - 2) % 32);
        let at = 4 + 4 * word;
        let old = &image[MOVED * BLOCK + at..][..4];
        let old = u32::from_be_bytes(old.try_into().expect("a word"));
        let new = if free {
            old | 1 << bit
        } else {
            old & !(1 << bit)
        };
        set_word(&mut image, MOVED, at, new, 0);
    }
    let report = Disk::open(&image).expect("opens").check();
    assert!(report.is_sound(), "{report}");

    // Enough to need every free block, the one after the root included.
    let free = DiskMut::open(&mut image).expect("opens").free_blocks() as usize;
    let data = free - 1 - free / 73;
    let mut writer = DiskMut::open(&mut image).expect("opens");
    writer
        .write_file("large", &vec![0xA5; data * 488])
        .expect("fits");
    let after = Disk::open(&image).expect("opens");
    let report = after.check();
    assert!(report.is_sound(), "{report}");
    assert_eq!(after.read("keep").expect("reads"), [7; 3000]);
}

/// AmigaDOS leaves a deleted file's blocks as they were, so a free block can
/// hold an old header, links and all.
#[test]
fn a_reused_block_brings_nothing_back() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let clean = disk(fs);
        let mut used = clean.clone();
        let writer = DiskMut::open(&mut used).expect("opens");
        let free = writer.free_blocks() as usize;
        let map = clean[(ROOT + 1) * BLOCK + 4..(ROOT + 2) * BLOCK].to_vec();
        let mut filled = 0;
        for block in 2..clean.len() / BLOCK {
            let bit = block - 2;
            let word = map[bit / 32 * 4..][..4].try_into().expect("a word");
            if u32::from_be_bytes(word) >> (bit % 32) & 1 == 1 {
                used[block * BLOCK..(block + 1) * BLOCK].fill(0x11);
                filled += 1;
            }
        }
        assert_eq!(filled, free);
        let mut expected = clean;
        for image in [&mut used, &mut expected] {
            let mut writer = DiskMut::open(image).expect("opens");
            writer.write_file("new", &[1; 40_000]).expect("fits");
            writer.create_dir("drawer").expect("fits");
        }
        let disk = Disk::open(&used).expect("opens");
        let report = disk.check();
        assert!(report.is_sound(), "{report}");
        // Every block that is in use matches a disk that was blank before.
        for path in ["new", "drawer"] {
            assert!(header_bytes(&used, path) == header_bytes(&expected, path));
        }
    }
}

#[test]
fn a_disk_with_an_untrustworthy_bitmap_is_not_written() {
    let refused = |change: &dyn Fn(&mut [u8])| {
        let mut image = disk(FileSystem::Ofs);
        change(&mut image);
        matches!(DiskMut::open(&mut image), Err(Error::Corrupt { .. }))
    };
    assert!(!refused(&|_| {}));
    // Marked invalid, as AmigaDOS leaves it when a write is interrupted.
    assert!(refused(&|image| set_word(image, ROOT, BLOCK - 200, 0, 20)));
    for block in [0, 1, ROOT as u32, 1760] {
        assert!(refused(&|image| set_word(
            image,
            ROOT,
            BLOCK - 196,
            block,
            20
        )));
    }
    assert!(refused(&|image| set_word(
        image,
        ROOT,
        BLOCK - 192,
        900,
        20
    )));
    assert!(refused(&|image| image[(ROOT + 1) * BLOCK + 9] ^= 1));
}

/// A change that cannot finish must not cost the file it was replacing.
#[test]
fn a_failed_change_leaves_the_disk_alone() {
    let before = disk(FileSystem::Ofs);
    let mut image = before.clone();
    let mut writer = DiskMut::open(&mut image).expect("opens");
    let too_big = vec![0; before.len()];
    assert!(matches!(
        writer.write_file("edit", &too_big),
        Err(Error::DiskFull { .. })
    ));
    assert!(matches!(
        writer.write_file("new drawer/big", &too_big),
        Err(Error::DiskFull { .. })
    ));
    let long = "x".repeat(31);
    assert!(writer.create_dir(&format!("drawer/{long}")).is_err());
    assert!(writer.as_disk().image().bytes() == before);

    // The failures must not stop a change that does fit.
    writer.write_file("edit", b"after").expect("fits");
    let report = Disk::open(&image).expect("opens").check();
    assert!(report.is_sound(), "{report}");
}

/// [`disk`] as an 82-cylinder image, its last two cylinders filled with data.
fn long_disk(fs: FileSystem) -> Vec<u8> {
    let mut image = disk(fs);
    let extra = DD_82.len() - DD.len();
    image.extend((0..extra).map(|i| (i * 7 + i / 512) as u8));
    image
}

#[test]
fn an_82_cylinder_image_reads_as_the_80_cylinder_disk_within_it() {
    for fs in [FileSystem::Ofs, FileSystem::Ffs] {
        let long = long_disk(fs);
        let opened = Disk::open(&long).expect("opens");
        assert_eq!(opened.geometry(), DD_82);
        assert_eq!(opened.geometry().volume(), DD);
        assert_eq!(opened.geometry().root_block() as usize, ROOT);
        opened.verify().expect("sound");
        let report = opened.check();
        assert!(report.is_sound(), "{report}");
        let short = Disk::open(&long[..DD.len()]).expect("opens");
        assert_eq!(
            opened.list("").expect("lists"),
            short.list("").expect("lists")
        );
        assert_eq!(opened.read("keep").expect("reads"), [7; 3000]);

        // The extra cylinders are sectors like any others.
        let image = opened.image();
        assert_eq!(
            image.track(80, 0).expect("reads"),
            &long[DD.len()..][..11 * BLOCK]
        );
        assert!(image.sector(81, 1, 10).expect("reads") == &long[DD_82.len() - BLOCK..]);
        assert!(image.sector(82, 0, 0).is_err());
    }
}

#[test]
fn changing_an_82_cylinder_image_leaves_the_extra_cylinders_alone() {
    for (fs, capacity) in [(FileSystem::Ofs, 488), (FileSystem::Ffs, 512)] {
        let before = long_disk(fs);
        let mut long = before.clone();
        let mut short = before[..DD.len()].to_vec();
        for image in [&mut long, &mut short] {
            let mut writer = DiskMut::open(image).expect("opens");
            writer.write_file("edit", b"after").expect("fits");
            // Every free block, then one more file than there is room for.
            let free = writer.free_blocks() as usize;
            let data = free - 1 - free / 73;
            writer
                .write_file("full", &vec![1; data * capacity])
                .expect("fits");
            assert!(matches!(
                writer.write_file("more", &[1; 40_000]),
                Err(Error::DiskFull { .. })
            ));
        }
        assert!(long[..DD.len()] == short);
        assert!(long[DD.len()..] == before[DD.len()..]);
    }
}

/// AmigaDOS cannot reach the extra cylinders, so a pointer there is damage.
#[test]
fn a_pointer_past_the_volume_is_damage() {
    let mut image = long_disk(FileSystem::Ofs);
    let keep = header(&image, "keep");
    set_word(&mut image, keep, 24 + 4 * 71, DD.blocks(), 20);
    let opened = Disk::open(&image).expect("opens");
    assert!(matches!(opened.read("keep"), Err(Error::Corrupt { .. })));
    assert!(!opened.check().is_sound());
}

#[test]
fn an_82_cylinder_disk_can_be_built_and_formatted() {
    let mut volume = Volume::new("KEEP", FileSystem::Ofs);
    volume.add_file("file", b"data").expect("adds");
    let short = volume.build().expect("builds");
    assert_eq!(short.len(), DD.len());
    let long = volume.set_geometry(DD_82).build().expect("builds");
    assert!(long[..DD.len()] == short);
    assert!(long[DD.len()..].iter().all(|&byte| byte == 0));

    let mut image = ImageMut::blank(DD_82);
    image[DD.len()..].fill(9);
    DiskMut::format(&mut image, "New", FileSystem::Ofs, false).expect("formats");
    assert!(image[DD.len()..].iter().all(|&byte| byte == 9));
}
