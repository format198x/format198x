//! `Disk::check` reports each fault once, under the kind its `Problem` docs
//! name (#107).

use super::block;
use crate::layout::{BSIZE, HT_SIZE, block_mut, checksum, name_hash, put_u32, read_u32};
use crate::{DD, Disk, Error, FileSystem, Problem, Volume};

fn reseal(image: &mut [u8], blk: u32) {
    let sum = checksum(block(image, blk), 20);
    put_u32(block_mut(image, blk), 20, sum);
}

fn header_of(image: &[u8], dir: u32, name: &str) -> u32 {
    read_u32(block(image, dir), 24 + 4 * name_hash(name, false))
}

#[test]
fn a_bad_ofs_data_block_is_reported_once() {
    let mut vol = Volume::new("Once", FileSystem::Ofs);
    vol.add_file("f", &[7u8; 1000]).unwrap();
    let mut image = vol.build().unwrap();
    let header = header_of(&image, DD.root_block(), "f");
    let first_data = read_u32(block(&image, header), 16);
    block_mut(&mut image, first_data)[20] ^= 1; // the stored checksum

    let problems = Disk::open(&image).unwrap().check().problems;
    assert_eq!(
        problems,
        [Problem::Checksum {
            block: first_data,
            what: "data",
            path: "f".to_owned(),
        }]
    );
}

#[test]
fn a_hash_chain_pointing_at_itself_is_a_hash_chain_loop() {
    let mut vol = Volume::new("Loop", FileSystem::Ofs);
    vol.add_file("f", b"data").unwrap();
    let mut image = vol.build().unwrap();
    let header = header_of(&image, DD.root_block(), "f");
    put_u32(block_mut(&mut image, header), BSIZE - 16, header);
    reseal(&mut image, header);

    let disk = Disk::open(&image).unwrap();
    assert_eq!(
        disk.check().problems,
        [Problem::Cycle {
            block: header,
            what: "hash chain",
        }]
    );
    assert_eq!(
        disk.verify(),
        Err(Error::Corrupt {
            what: "hash chain loop"
        })
    );
}

#[test]
fn a_directory_that_contains_itself_is_still_a_directory_cycle() {
    let mut vol = Volume::new("Cycle", FileSystem::Ofs);
    vol.add_dir("d").unwrap();
    let mut image = vol.build().unwrap();
    let dir = header_of(&image, DD.root_block(), "d");
    // Any slot of d's own table pointing back at d.
    let slot = (name_hash("d", false) + 1) % HT_SIZE;
    put_u32(block_mut(&mut image, dir), 24 + 4 * slot, dir);
    reseal(&mut image, dir);

    let disk = Disk::open(&image).unwrap();
    let cycles: Vec<_> = disk
        .check()
        .problems
        .into_iter()
        .filter(|p| matches!(p, Problem::Cycle { .. }))
        .collect();
    // Two tables now point at d, so it is also reported as doubly owned.
    assert_eq!(
        cycles,
        [Problem::Cycle {
            block: dir,
            what: "directory",
        }]
    );
    assert_eq!(
        disk.verify(),
        Err(Error::Corrupt {
            what: "directory cycle"
        })
    );
}
