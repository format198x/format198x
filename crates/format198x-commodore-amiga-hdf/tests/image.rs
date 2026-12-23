mod common;

use format198x_commodore_amiga_hdf::{Error, IMAGE_SIZE, Volume};

const BLOCK: usize = 512;
const PARTITION_START: usize = 32 * BLOCK;
const ROOT: usize = 2032;
const BITMAP: usize = ROOT + 1;

fn word(bytes: &[u8], index: usize) -> u32 {
    u32::from_be_bytes(
        bytes[index * 4..][..4]
            .try_into()
            .expect("read four-byte word"),
    )
}

fn checksum(bytes: &[u8]) -> u32 {
    (0..bytes.len() / 4).fold(0u32, |sum, index| sum.wrapping_add(word(bytes, index)))
}

fn block(volume: &[u8], index: usize) -> &[u8] {
    &volume[index * BLOCK..][..BLOCK]
}

#[test]
fn whole_disk_layout_and_partition_relative_pointers() {
    let fixture = common::volume();
    let image = fixture.build().expect("build fixture");
    assert_eq!(image, fixture.build().expect("rebuild fixture"));
    assert_eq!(image.len(), IMAGE_SIZE);
    let (reserved, volume) = image.split_at(PARTITION_START);
    let rdb = block(reserved, 0);
    let part = block(reserved, 1);
    for record in [rdb, part] {
        assert_eq!(word(record, 1), 64);
        assert_eq!(checksum(&record[..256]), 0);
    }
    assert_eq!(&rdb[..4], b"RDSK");
    assert_eq!(word(rdb, 4), 512);
    assert_eq!(word(rdb, 7), 1);
    assert_eq!(word(rdb, 8), u32::MAX);
    assert_eq!((word(rdb, 16), word(rdb, 17), word(rdb, 18)), (128, 32, 1));
    assert_eq!((word(rdb, 32), word(rdb, 33)), (0, 31));
    assert_eq!(word(rdb, 38), 1);
    assert_eq!(&part[..4], b"PART");
    assert_eq!(word(part, 4), u32::MAX);
    assert_eq!(word(part, 5), 0);
    assert_eq!(&part[36..40], b"\x03DH1");
    assert_eq!((word(part, 41), word(part, 42)), (1, 127));
    assert_eq!(word(part, 48), u32::from_be_bytes(*b"DOS\x01"));
    assert!(reserved[2 * BLOCK..].iter().all(|byte| *byte == 0));

    assert_eq!(volume.len(), 4064 * BLOCK);
    assert_eq!(&volume[..4], b"DOS\x01");
    let root = block(volume, ROOT);
    assert_eq!(checksum(root), 0);
    assert_eq!(word(root, 79), BITMAP as u32);
    assert_eq!(checksum(block(volume, BITMAP)), 0);

    let docs = block(volume, ROOT + 2);
    let nested = block(volume, ROOT + 3);
    let hello = block(volume, ROOT + 4);
    let payload = block(volume, ROOT + 6);
    let extension = word(payload, 126) as usize;
    for (header, parent) in [
        (docs, ROOT),
        (nested, ROOT + 2),
        (hello, ROOT + 3),
        (payload, ROOT + 2),
    ] {
        assert_eq!(word(header, 125), parent as u32);
        assert_eq!(checksum(header), 0);
    }
    assert_eq!(
        &block(volume, word(hello, 77) as usize)[..common::TEXT.len()],
        common::TEXT
    );
    assert_eq!(extension, ROOT + 7);
    let extension = block(volume, extension);
    assert_eq!(checksum(extension), 0);
    assert_eq!(word(extension, 0), 16);
    assert_eq!(word(extension, 125), (ROOT + 6) as u32);
    assert_eq!(word(extension, 126), 0);
    assert_eq!(word(extension, 2), 7);
}

#[test]
fn fills_bitmap_without_touching_rdb_or_reserved_boot_blocks() {
    // 4,004 raw data blocks plus 56 header and extension blocks use all 4,060
    // available blocks. The last file block can be only partly occupied.
    let mut volume = Volume::new("Full");
    volume
        .add_file("full", &vec![0x99; 4004 * BLOCK])
        .expect("add exact-capacity file");
    let full = volume.build().expect("build full image");
    assert!(
        block(&full[PARTITION_START..], BITMAP)
            .iter()
            .all(|byte| *byte == 0)
    );
    volume
        .add_file("overflow", b"")
        .expect("add empty file to tree");
    assert_eq!(
        volume.build(),
        Err(Error::DiskFull {
            needed: 1,
            available: 0
        })
    );

    let mut volume = Volume::new("Oversized");
    volume
        .add_file("too-big", &vec![0; 4004 * BLOCK + 1])
        .expect("add oversized file to tree");
    assert_eq!(
        volume.build(),
        Err(Error::DiskFull {
            needed: 4061,
            available: 4060
        })
    );
}

#[test]
fn rejects_invalid_or_conflicting_paths() {
    let mut volume = Volume::new("Paths");
    for path in [
        "",
        "/dir",
        "dir/",
        "dir//child",
        "dir/../child",
        ".",
        "DH0:file",
        "a\0b",
        "€",
        "a\u{80}b",
    ] {
        assert!(volume.add_file(path, b"").is_err(), "{path:?}");
    }
    assert!(volume.add_dir(&"a/".repeat(128)).is_err());
    volume
        .add_file("Docs/ReadMe", b"original")
        .expect("add original file");
    assert!(volume.add_file("docs/README", b"collision").is_err());
    assert!(volume.add_dir("docs/readme/child").is_err());
    assert!(volume.add_file("docs", b"directory collision").is_err());
    assert!(Volume::new("invalid:label").build().is_err());
}
