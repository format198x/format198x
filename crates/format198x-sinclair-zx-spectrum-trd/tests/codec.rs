use format198x_sinclair_zx_spectrum_trd::{Error, Geometry, decode, encode};

fn image(disk_type: u8, length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    bytes[0x8e3] = disk_type;
    bytes[0x8e7] = 0x10;
    bytes
}

#[test]
fn decodes_all_full_geometries_without_losing_reserved_bytes() {
    for (code, size, geometry, last) in [
        (0x16, 655_360, Geometry::Tracks80DoubleSided, (79, 1)),
        (0x17, 327_680, Geometry::Tracks40DoubleSided, (39, 1)),
        (0x18, 327_680, Geometry::Tracks80SingleSided, (79, 0)),
        (0x19, 163_840, Geometry::Tracks40SingleSided, (39, 0)),
    ] {
        let mut bytes = image(code, size);
        bytes[size - 1] = code;
        let disk = decode(&bytes).expect("full image");
        assert_eq!(disk.geometry(), geometry);
        let (track, side) = last;
        assert_eq!(
            disk.sector(track, side, 15).expect("last sector")[255],
            code
        );
        assert_eq!(disk.sector(track + 1, side, 0), None);
        assert_eq!(disk.sector(track, side + 1, 0), None);
        assert_eq!(disk.sector(track, side, 16), None);
        assert_eq!(encode(disk), bytes);
    }
}

#[test]
fn reads_code_file_across_side_and_track_boundaries() {
    let mut bytes = image(0x16, 655_360);
    // Three sectors from the last sector of logical track 3 (track 1, side 1)
    // into logical track 4 (track 2, side 0). Sector 0 of side 1 is a decoy.
    bytes[0..16].copy_from_slice(b"MARKER  C\x00\x80\x58\x02\x03\x0f\x03");
    bytes[0x3f00..0x4000].fill(0x3f);
    bytes[0x4000..0x4100].fill(0x40);
    bytes[0x4100..0x4200].fill(0x41);
    bytes[0x5000..0x5100].fill(0x50);

    let disk = decode(&bytes).expect("full image");
    let directory = disk.sector(0, 0, 0).expect("first directory sector");
    assert_eq!(&directory[..9], b"MARKER  C");
    assert_eq!(&directory[13..16], &[3, 15, 3]);
    assert_eq!(disk.sector(1, 1, 15), Some(&[0x3f; 256]));
    assert_eq!(disk.sector(2, 0, 0), Some(&[0x40; 256]));
    assert_eq!(disk.sector(2, 0, 1), Some(&[0x41; 256]));
    assert_eq!(disk.sector(2, 1, 0), Some(&[0x50; 256]));
}

#[test]
fn rejects_compact_images_and_contradictory_information() {
    assert_eq!(decode(&[0; 0x8ff]), Err(Error::MissingInformationSector));
    let mut bytes = image(0x16, 655_360);
    assert_eq!(
        decode(&bytes[..24_576]),
        Err(Error::WrongImageSize {
            expected: 655_360,
            actual: 24_576
        })
    );
    bytes.push(0);
    assert_eq!(
        decode(&bytes),
        Err(Error::WrongImageSize {
            expected: 655_360,
            actual: 655_361
        })
    );
    bytes[0x8e3] = 0x20;
    assert_eq!(decode(&bytes), Err(Error::UnknownDiskType(0x20)));
    bytes[0x8e7] = 0;
    assert_eq!(decode(&bytes), Err(Error::InvalidDiskId(0)));
}
