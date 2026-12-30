use format198x_sinclair_zx_spectrum_trd::{Disk, Error, File, Geometry, decode, pack_files};

const FULL: usize = 655_360;
const FIRST_TRACK: usize = 4096;

/// A disk with a file of three sectors and then one of two. The second file
/// ends 44 bytes into its last sector.
fn image() -> Vec<u8> {
    let files = [
        File {
            header: b"FIRST   C\x00\x80\x00\x03\x03",
            sectors: &[1; 768],
        },
        File {
            header: b"SECOND  C\x00\x80\x2c\x01\x02",
            sectors: &[2; 512],
        },
    ];
    pack_files(Geometry::Tracks80DoubleSided, *b"LABEL   ", &files).expect("a disk")
}

fn second_file_missing(needed: usize, actual: usize) -> Error {
    Error::MissingFileData {
        name: *b"SECOND  ",
        needed,
        actual,
    }
}

#[test]
fn a_disk_without_its_unused_end_reads_as_the_full_one() {
    let full = image();
    let end = FIRST_TRACK + 5 * 256;
    for length in [end, end + 1, end + 256, FULL - 1, FULL] {
        let disk = Disk::from_bytes(&full[..length]).expect("a cut-short disk");
        assert_eq!(disk.image().as_bytes(), full, "{length} bytes");
        assert_eq!(decode(disk.image().as_bytes()), Ok(disk.image()));
    }
}

#[test]
fn an_image_may_stop_at_the_last_files_last_byte() {
    let full = image();
    let end = FIRST_TRACK + 3 * 256 + 300;
    let disk = Disk::from_bytes(&full[..end]).expect("all of both files");
    assert_eq!(disk.image().as_bytes()[..end], full[..end]);
    assert!(disk.image().as_bytes()[end..].iter().all(|&byte| byte == 0));
    assert_eq!(
        Disk::from_bytes(&full[..end - 1]),
        Err(second_file_missing(end, end - 1))
    );
}

#[test]
fn a_file_that_runs_past_the_end_is_damage() {
    let full = image();
    let error = Disk::from_bytes(&full[..FIRST_TRACK + 768]).expect_err("no second file");
    assert_eq!(
        error,
        second_file_missing(FIRST_TRACK + 1068, FIRST_TRACK + 768)
    );
    assert_eq!(
        error.to_string(),
        "TR-DOS file \"SECOND\" needs 5164 bytes of the image, got 4864"
    );
}

#[test]
fn a_file_needs_every_sector_whatever_its_length_says() {
    let mut full = image();
    full[16 + 11..16 + 13].fill(0);
    let last = FIRST_TRACK + 4 * 256;
    assert!(Disk::from_bytes(&full[..=last]).is_ok());
    assert_eq!(
        Disk::from_bytes(&full[..last]),
        Err(second_file_missing(last + 1, last))
    );
    // A length greater than the sectors hold does not ask for more of them.
    full[16 + 11..16 + 13].fill(0xff);
    assert!(Disk::from_bytes(&full[..last + 256]).is_ok());
}

#[test]
fn a_deleted_file_may_be_missing() {
    let mut full = image();
    full[16] = 1;
    let disk = Disk::from_bytes(&full[..FIRST_TRACK + 768]).expect("the live file");
    assert_eq!(disk.entries().count(), 2);
}

#[test]
fn the_first_track_is_required() {
    let empty = pack_files(Geometry::Tracks40SingleSided, *b"EMPTY   ", &[]).expect("a disk");
    let disk = Disk::from_bytes(&empty[..FIRST_TRACK]).expect("an empty disk");
    assert_eq!(disk.image().as_bytes(), empty);
    assert_eq!(
        Disk::from_bytes(&empty[..FIRST_TRACK - 1]),
        Err(Error::WrongImageSize {
            expected: 163_840,
            actual: FIRST_TRACK - 1
        })
    );
}

#[test]
fn other_faults_are_still_refused() {
    let mut full = image();
    // A full image is taken as it is, even if its directory is not sound.
    full[16 + 15] = 0xff;
    assert!(Disk::from_bytes(&full).is_ok());
    assert!(matches!(
        Disk::from_bytes(&full[..FULL - 1]),
        Err(Error::MissingFileData { .. })
    ));
    full.push(0);
    assert_eq!(
        Disk::from_bytes(&full),
        Err(Error::WrongImageSize {
            expected: FULL,
            actual: FULL + 1
        })
    );
    assert_eq!(
        Disk::from_bytes(&full[..0x8ff]),
        Err(Error::MissingInformationSector)
    );
    full[0x8e3] = 0x20;
    assert_eq!(
        Disk::from_bytes(&full[..FIRST_TRACK]),
        Err(Error::UnknownDiskType(0x20))
    );
}
