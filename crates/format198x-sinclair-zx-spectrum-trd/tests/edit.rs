use format198x_sinclair_zx_spectrum_trd::{
    Disk, EditError, Error, Geometry, SECTOR_SIZE, decode, directory, pack_files,
};

const EMPTY: [u8; 8] = *b"        ";

fn disk() -> Disk {
    Disk::new(Geometry::Tracks80DoubleSided, EMPTY)
}

/// A code file called `name` of `length` bytes.
fn header(name: u8, length: usize) -> [u8; 14] {
    let mut header = *b"        C\0\x80\0\0\0";
    header[0] = name;
    header[11..13].copy_from_slice(&(length as u16).to_le_bytes());
    header[13] = length.div_ceil(SECTOR_SIZE) as u8;
    header
}

fn add(disk: &mut Disk, name: u8, length: usize) -> Result<usize, EditError> {
    disk.add(&header(name, length), &vec![name; length])
}

/// Each entry's first byte, its sectors, and where it starts.
fn places(disk: &Disk) -> Vec<[u8; 4]> {
    let place = |e: format198x_sinclair_zx_spectrum_trd::Entry| {
        [e.bytes[0], e.sectors(), e.bytes[14], e.bytes[15]]
    };
    disk.entries().map(place).collect()
}

/// The first free sector and track, the files, the free sectors and the
/// deleted files.
fn info(disk: &Disk) -> (u8, u8, u8, u16, u8) {
    let info = disk.image().sector(0, 0, 8).expect("an information sector");
    let free = u16::from_le_bytes([info[229], info[230]]);
    (info[225], info[226], info[228], free, info[244])
}

#[test]
fn a_new_disk_is_an_empty_packed_one() {
    let packed = pack_files(Geometry::Tracks80DoubleSided, EMPTY, &[]).expect("an empty disk");
    assert_eq!(disk().image().as_bytes(), packed);
    assert_eq!(info(&disk()), (0, 1, 0, 2544, 0));
    let read = decode(&packed).expect("a disk");
    assert_eq!(Disk::from(read), disk());
}

#[test]
fn files_go_one_after_another() {
    let mut disk = disk();
    assert_eq!(add(&mut disk, b'a', 3), Ok(0));
    assert_eq!(add(&mut disk, b'b', 300), Ok(1));
    assert_eq!(places(&disk), [[b'a', 1, 0, 1], [b'b', 2, 1, 1]]);
    assert_eq!(info(&disk), (3, 1, 2, 2541, 0));
    let sector = disk.image().sector(0, 1, 2).expect("a sector");
    assert_eq!(sector[..44], [b'b'; 44]);
    assert_eq!(sector[44..], [0; 212]);
}

#[test]
fn deleting_the_last_file_frees_its_sectors_but_not_its_data() {
    let mut disk = disk();
    assert_eq!(add(&mut disk, b'a', 3), Ok(0));
    assert_eq!(add(&mut disk, b'b', 300), Ok(1));
    assert_eq!(disk.delete(1), Ok(()));
    assert_eq!(places(&disk), [[b'a', 1, 0, 1]]);
    assert_eq!(info(&disk), (1, 1, 1, 2543, 0));
    assert_eq!(add(&mut disk, b'c', 5), Ok(1));
    let sector = disk.image().sector(0, 1, 1).expect("a sector");
    assert_eq!(sector[..5], [b'c'; 5]);
    assert_eq!(sector[5..], [b'b'; 251]);
}

#[test]
fn deleting_another_file_keeps_its_place() {
    let mut disk = disk();
    assert_eq!(add(&mut disk, b'a', 3), Ok(0));
    assert_eq!(add(&mut disk, b'b', 300), Ok(1));
    assert_eq!(disk.delete(0), Ok(()));
    assert_eq!(places(&disk), [[1, 1, 0, 1], [b'b', 2, 1, 1]]);
    assert_eq!(info(&disk), (3, 1, 2, 2541, 1));
    assert_eq!(disk.delete(0), Err(EditError::NoSuchFile));
    assert_eq!(disk.append(0, &[1]), Err(EditError::NoSuchFile));
    assert_eq!(disk.delete(2), Err(EditError::NoSuchFile));
}

#[test]
fn adding_to_a_file_moves_the_ones_after_it() {
    let mut disk = disk();
    for (name, length) in [(b'a', 3), (b'b', 300), (b'c', 2)] {
        assert!(add(&mut disk, name, length).is_ok());
    }
    let before = disk.image().sector(0, 1, 3).copied();
    assert_eq!(disk.append(0, &[b'+'; 600]), Ok(()));
    assert_eq!(
        places(&disk),
        [[b'a', 4, 0, 1], [b'b', 2, 4, 1], [b'c', 1, 6, 1]]
    );
    assert_eq!(info(&disk), (7, 1, 3, 2537, 0));
    assert_eq!(disk.image().sector(0, 1, 6).copied(), before);
    let last = disk.image().sector(0, 1, 3).expect("a sector");
    assert_eq!(last[..88], [b'+'; 88]);
    // The rest is what the third file left behind.
    assert_eq!(last[88..], [0; 168]);
    // The recorded length stays.
    let entry = disk.entries().next().expect("a file");
    assert_eq!(entry.bytes[11..13], [3, 0]);
}

#[test]
fn a_disk_holds_so_much_and_no_more() {
    let mut disk = disk();
    for _ in 0..9 {
        assert!(add(&mut disk, b'a', 0xFF00).is_ok());
    }
    let full = disk.clone();
    assert_eq!(add(&mut disk, b'b', 0xFA00), Err(EditError::DiskFull));
    assert_eq!(disk.append(0, &[1]), Err(EditError::FileTooLong));
    assert_eq!(disk, full);
    assert_eq!(add(&mut disk, b'b', 0xF900), Ok(9));
    assert_eq!(info(&disk), (0, 160, 10, 0, 0));
    assert_eq!(disk.append(9, &[1]), Err(EditError::DiskFull));

    let mut disk = Disk::new(Geometry::Tracks40SingleSided, EMPTY);
    for index in 0..128 {
        assert_eq!(add(&mut disk, b'a', 1), Ok(index));
    }
    assert_eq!(add(&mut disk, b'a', 1), Err(EditError::DirectoryFull));
}

#[test]
fn a_header_has_to_describe_its_data() {
    let mut disk = disk();
    for (sectors, length) in [(1, 0), (1, 257), (2, 256), (0, 0)] {
        let mut header = header(b'a', 1);
        header[13] = sectors;
        let wrong = EditError::DataLength {
            sectors: sectors.into(),
            actual: length,
        };
        assert_eq!(disk.add(&header, &vec![0; length]), Err(wrong));
    }
    for name in [0, 1] {
        assert_eq!(add(&mut disk, name, 1), Err(EditError::InactiveEntry));
    }
}

#[test]
fn a_damaged_directory_is_refused() {
    let mut good = disk();
    for name in *b"ab" {
        assert!(add(&mut good, name, 1).is_ok());
    }
    let damaged = |at: usize, byte: u8| {
        let mut bytes = good.image().as_bytes().to_vec();
        bytes[at] = byte;
        Disk::from(decode(&bytes).expect("a disk"))
    };
    let wrong = Err(EditError::Inconsistent);
    // A file count that disagrees, a free sector in the directory, one past
    // the end, and files out of order.
    assert_eq!(add(&mut damaged(2048 + 228, 5), b'c', 1), wrong.map(|()| 0));
    assert_eq!(add(&mut damaged(2048 + 226, 0), b'c', 1), wrong.map(|()| 0));
    assert_eq!(
        add(&mut damaged(2048 + 226, 255), b'c', 1),
        wrong.map(|()| 0)
    );
    assert_eq!(damaged(2048 + 226, 9).delete(1), wrong);
    assert_eq!(damaged(16 + 15, 0).append(0, &[1]), wrong);
}

#[test]
fn a_directory_can_be_read_from_an_image_cut_short() {
    let mut disk = disk();
    add(&mut disk, b'a', 300).expect("room");
    add(&mut disk, b'b', 5).expect("room");
    let image = disk.image().as_bytes();
    // The first track, and three sectors of files.
    let short = &image[..19 * SECTOR_SIZE];
    assert!(decode(short).is_err());
    let files: Vec<&[u8]> = directory(short)
        .expect("an information sector")
        .map(|entry| &short[entry.offset()..][..usize::from(entry.length())])
        .collect();
    assert_eq!(files, [&[b'a'; 300][..], &[b'b'; 5][..]]);

    assert_eq!(
        directory(&image[..8 * SECTOR_SIZE]).err(),
        Some(Error::MissingInformationSector)
    );
    assert_eq!(
        directory(&[0; 9 * SECTOR_SIZE]).err(),
        Some(Error::InvalidDiskId(0))
    );
}
