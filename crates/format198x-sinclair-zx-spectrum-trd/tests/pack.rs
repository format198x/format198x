use format198x_sinclair_zx_spectrum_trd::{File, Geometry, PackError, decode, pack_files};

#[test]
fn packs_a_catalogue_and_payload_across_a_side_and_track_boundary() {
    let filler = [6; 47 * 256];
    let marker = [[0x3f; 256], [0x40; 256], [0x41; 256]].concat();
    let files = [
        File {
            header: b"FILLER  C\x00\x80\x00\x2f\x2f",
            sectors: &filler,
        },
        File {
            header: b"MARKER  C\x00\x80\x58\x02\x03",
            sectors: &marker,
        },
    ];
    let packed = pack_files(Geometry::Tracks80DoubleSided, *b"SCL     ", &files)
        .expect("files fit in the disk");
    let disk = decode(&packed).expect("packed disk has valid geometry");
    let directory = disk.sector(0, 0, 0).expect("directory sector");
    assert_eq!(
        &directory[..33],
        b"FILLER  C\x00\x80\x00\x2f\x2f\x00\x01MARKER  C\x00\x80\x58\x02\x03\x0f\x03\x00"
    );
    let info = disk.sector(0, 0, 8).expect("information sector");
    assert_eq!(&info[225..232], &[2, 4, 0x16, 2, 0xbe, 0x09, 0x10]);
    assert_eq!(&info[245..253], b"SCL     ");
    assert_eq!(disk.sector(0, 1, 0), Some(&[6; 256]));
    assert_eq!(disk.sector(1, 1, 15), Some(&[0x3f; 256]));
    assert_eq!(disk.sector(2, 0, 0), Some(&[0x40; 256]));
    assert_eq!(disk.sector(2, 0, 1), Some(&[0x41; 256]));
    assert_eq!(disk.sector(2, 0, 2), Some(&[0; 256]));
}

#[test]
fn rejects_invalid_records_and_checks_both_capacities() {
    let mut file = File {
        header: b"EXAMPLE C\x00\x80\x01\x00\x01",
        sectors: &[8; 256],
    };
    let geometry = Geometry::Tracks40SingleSided;
    let label = *b"PACK    ";

    assert_eq!(
        pack_files(geometry, label, &[file; 129]),
        Err(PackError::DirectoryFull)
    );
    file.sectors = &[0];
    assert_eq!(
        pack_files(geometry, label, &[file]),
        Err(PackError::SectorLength {
            file: 0,
            expected: 256,
            actual: 1
        })
    );
    file.header = b"\x00XAMPLE C\x00\x80\x01\x00\x01";
    assert_eq!(
        pack_files(geometry, label, &[file]),
        Err(PackError::InactiveEntry { file: 0 })
    );

    let payload = vec![0; 255 * 256];
    let large = File {
        header: b"LARGE   C\x00\x80\x00\xff\xff",
        sectors: &payload,
    };
    assert_eq!(
        pack_files(geometry, label, &[large; 3]),
        Err(PackError::DiskFull)
    );
    let final_payload = vec![0x5a; 114 * 256];
    let final_file = File {
        header: b"FINAL   C\x00\x80\x00\x72\x72",
        sectors: &final_payload,
    };
    let packed = pack_files(geometry, label, &[large, large, final_file]).expect("624 sectors fit");
    let disk = decode(&packed).expect("valid full disk");
    let info = disk.sector(0, 0, 8).expect("information sector");
    assert_eq!(&info[225..232], &[0, 40, 0x19, 3, 0, 0, 0x10]);
    assert_eq!(disk.sector(39, 0, 15), Some(&[0x5a; 256]));
}
