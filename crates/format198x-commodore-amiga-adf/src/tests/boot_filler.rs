//! A boot area holding Kickstart 1.x `Format`'s sector filler is a formatted,
//! never-installed disk, not a broken bootstrap (#115). The bytes are built
//! here in the two shapes Commodore's Workbench 1.x Extras disks show, not
//! copied from those disks.

use crate::layout::{BSIZE, put_u32};
use crate::{Disk, Error, FileSystem, Problem, Volume};

fn data_disk() -> Vec<u8> {
    let mut vol = Volume::new("Extras", FileSystem::Ofs);
    vol.add_file("readme", b"text").unwrap();
    vol.build().unwrap()
}

/// `DOS\0`, `DOS\1`, … `DOS\xff` across both boot sectors.
fn counting_filler(image: &mut [u8]) {
    let (words, _) = image[..2 * BSIZE].as_chunks_mut::<4>();
    for (i, word) in words.iter_mut().enumerate() {
        *word = [b'D', b'O', b'S', i as u8];
    }
}

/// Sector 0 all `DOS\0`, sector 1 counting from `DOS\x80`.
fn repeated_then_counting_filler(image: &mut [u8]) {
    counting_filler(image);
    let (words, _) = image[..BSIZE].as_chunks_mut::<4>();
    for word in words {
        *word = *b"DOS\0";
    }
}

#[test]
fn format_filler_in_the_boot_area_is_not_a_broken_bootstrap() {
    for fill in [counting_filler, repeated_then_counting_filler] {
        let mut image = data_disk();
        fill(&mut image);
        let disk = Disk::open(&image).unwrap();
        assert!(disk.check().is_sound(), "{}", disk.check());
        disk.verify().unwrap();
        assert!(disk.volume_provenance().unwrap().boot_checksum_valid);
        assert_eq!(disk.read("readme").unwrap(), b"text");
    }
}

#[test]
fn one_word_of_code_in_the_filler_is_still_a_broken_bootstrap() {
    let mut image = data_disk();
    counting_filler(&mut image);
    put_u32(&mut image, 12, 0x43fa_0018); // lea dos.library(pc),a1
    let disk = Disk::open(&image).unwrap();
    assert_eq!(disk.check().problems, [Problem::BootChecksum]);
    assert_eq!(
        disk.verify(),
        Err(Error::Corrupt {
            what: "boot checksum"
        })
    );
}
