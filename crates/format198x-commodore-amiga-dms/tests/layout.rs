//! Archives built by hand, for what the real ones don't show.

mod support;

use format198x_commodore_amiga_dms::{Archive, Error, is_dms};
use support::{TRACK, Track, header, plain, put, seal_header};

fn track(fill: u8) -> Vec<u8> {
    vec![fill; TRACK]
}

fn archive(tracks: &[Vec<u8>]) -> Vec<u8> {
    let mut archive = header(0, 7, 7);
    archive.extend(tracks.concat());
    archive
}

/// Reads an archive of one track packed this way.
fn packed(
    mode: u8,
    flags: u8,
    packed: &[u8],
    middle: usize,
    data: &[u8],
) -> Result<Archive, Error> {
    Archive::read(&archive(&[Track {
        number: 7,
        mode,
        flags,
        packed,
        middle,
        data,
    }
    .write()]))
}

#[test]
fn only_archives_are_recognised() {
    assert!(is_dms(&header(0, 0, 79)));
    for other in [b"".as_slice(), b"DMS", b"DOS\0"] {
        assert!(!is_dms(other));
        assert_eq!(Archive::read(other), Err(Error::NotDms));
    }
}

#[test]
fn a_high_density_disk_has_tracks_twice_as_long() {
    let mut archive = header(16, 1, 2);
    archive.extend(plain(1, &[1; TRACK * 2]));
    archive.extend(plain(2, &[2; TRACK * 2]));
    let disk = Archive::read(&archive).unwrap().disk;
    assert_eq!(disk.len(), 1_802_240);
    assert_eq!(disk[TRACK * 2 - 1..][..2], [0, 1]);
    assert_eq!(disk[TRACK * 4 - 1..][..2], [1, 2]);
    assert_eq!(disk[TRACK * 6 - 1..][..2], [2, 0]);
}

#[test]
fn the_last_copy_of_a_track_is_the_one_that_stays() {
    let disk = Archive::read(&archive(&[plain(7, &track(1)), plain(7, &track(2))]));
    assert_eq!(disk.unwrap().disk[TRACK * 7], 2);
}

#[test]
fn texts_and_advertising_boot_blocks_stay_off_the_disk() {
    let archive = archive(&[
        plain(0xFFFF, b"a banner"),
        plain(0xFFFF, b"another"),
        plain(0, &[1; 1024]),
        plain(7, &track(2)),
        plain(80, b"a description"),
        plain(0xFFFE, b"something else"),
    ]);
    let read = Archive::read(&archive).unwrap();
    assert_eq!(read.banner.as_deref(), Some(b"a banner".as_slice()));
    assert_eq!(read.file_id.as_deref(), Some(b"a description".as_slice()));
    assert_eq!(read.missing.len(), 79);
    assert_eq!(read.disk[0], 0);
}

#[test]
fn a_text_that_does_not_unpack_is_left_out() {
    let banner = Track {
        number: 0xFFFF,
        mode: 1,
        flags: 0,
        packed: b"short",
        middle: 9,
        data: b"not short",
    };
    let read = Archive::read(&archive(&[banner.write(), plain(7, &track(2))])).unwrap();
    assert_eq!(read.banner, None);
}

#[test]
fn a_boot_block_stored_without_the_rest_of_its_track_is_padded() {
    let mut data = vec![3; 1024];
    data.resize(TRACK, 0);
    let read = packed(0, 0, &[3; 1024], 1024, &data).unwrap();
    assert_eq!(read.disk[TRACK * 7..][..TRACK], data);
}

#[test]
fn anything_after_the_last_track_is_ignored() {
    for rest in [
        b"\0\0\0".as_slice(),
        b"Call our bulletin board today!",
        b"T",
    ] {
        let mut archive = archive(&[plain(7, &track(1))]);
        archive.extend(rest);
        assert!(Archive::read(&archive).is_ok());
    }
}

#[test]
fn a_track_the_header_promises_must_be_there() {
    let mut archive = header(0, 7, 8);
    archive.extend(plain(7, &track(1)));
    assert_eq!(Archive::read(&archive), Err(Error::MissingTrack(8)));
    // Unless tracks were added later. DMS doesn't keep the header's range right then.
    put(&mut archive, 10, 4);
    seal_header(&mut archive);
    assert_eq!(Archive::read(&archive).unwrap().missing.len(), 79);
}

#[test]
fn headers_that_make_no_sense_are_refused() {
    let whole = archive(&[plain(7, &track(1))]);
    let read = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut archive = whole.clone();
        change(&mut archive);
        Archive::read(&archive).map(|_| ())
    };
    assert_eq!(read(&|_| ()), Ok(()));
    assert_eq!(read(&|a| a.truncate(30)), Err(Error::Truncated));
    assert_eq!(read(&|a| a.truncate(60)), Err(Error::Truncated));
    assert_eq!(read(&|a| a.truncate(500)), Err(Error::Truncated));
    assert_eq!(read(&|a| a.truncate(56)), Err(Error::NoTracks));
    assert_eq!(read(&|a| a[20] ^= 1), Err(Error::DamagedHeader));
    assert_eq!(read(&|a| a[60] ^= 1), Err(Error::DamagedTrackHeader));
    assert_eq!(read(&|a| a[600] ^= 1), Err(Error::DamagedTrack(7)));
    // The sum is the same, but not the CRC.
    let swapped = |a: &mut Vec<u8>| {
        a[600] += 1;
        a[601] -= 1;
    };
    assert_eq!(read(&swapped), Err(Error::DamagedTrack(7)));
    let fms = |a: &mut Vec<u8>| {
        put(a, 50, 7);
        seal_header(a);
    };
    assert_eq!(read(&fms), Err(Error::NotADisk));
}

#[test]
fn tracks_that_make_no_sense_are_refused() {
    let wrong = Err(Error::WrongTrackSize(7));
    assert_eq!(Archive::read(&archive(&[plain(7, &[0; 40_000])])), wrong);
    assert_eq!(Archive::read(&archive(&[plain(7, &[0; 11_000])])), wrong);
    let mixed = [plain(6, &[0; 5120]), plain(7, &track(0))];
    assert_eq!(Archive::read(&archive(&mixed)), wrong);

    let unknown = Error::UnknownMode { track: 7, mode: 9 };
    assert_eq!(packed(9, 0, b"", 0, &track(0)), Err(unknown));

    for number in [7, 0xFFFF] {
        let many = vec![plain(number, &track(0)); 257];
        assert_eq!(Archive::read(&archive(&many)), Err(Error::TooManyTracks));
    }
}

#[test]
fn packed_data_that_makes_no_sense_is_refused() {
    let damaged = Err(Error::DamagedTrack(7));
    let blank = track(0);
    // Nothing to unpack.
    for mode in 1..=6 {
        assert_eq!(packed(mode, 7, b"", 100, &blank), damaged, "mode {mode}");
    }
    // A run longer than the track.
    assert_eq!(packed(1, 0, b"\x90\xFF\0\xFF\xFF", 5, &blank), damaged);
    // The checksum of other bytes.
    assert_eq!(packed(1, 0, b"\x90\xFF\x01\x2C\0", 5, &blank), damaged);
    // Heavy data that needs the codes of a track before it.
    assert_eq!(packed(6, 0, &[0; 100], TRACK, &blank), damaged);
    // Heavy codes: too few to cover every pattern, too many, and too many symbols.
    // Each has enough zeros after it to unpack a blank track, if the codes were allowed.
    for codes in [b"\x00\x84\x00", b"\x01\x84\x21", b"\xFF\x84\x20"] {
        let mut data = codes.to_vec();
        data.resize(2000, 0);
        assert_eq!(packed(6, 2, &data, TRACK, &blank), damaged, "{codes:02X?}");
    }
}

/// Heavy codes with one symbol, which takes no bits. The blank track is all zeros, or
/// copies of the zeros that the history starts with.
#[test]
fn a_heavy_track_of_one_symbol_takes_no_data() {
    let read = |codes: &[u8]| packed(6, 2, codes, TRACK, &track(0)).map(|read| read.missing.len());
    assert_eq!(read(b"\0\0\0\0"), Ok(79));
    // 44 copies of 256 fill the track, but copies of 255 don't end where it does.
    assert_eq!(read(b"\0\x7F\x40\0"), Ok(79));
    assert_eq!(read(b"\0\x7F\0\0"), Err(Error::DamagedTrack(7)));
}

#[test]
fn a_heavy_symbol_out_of_range_is_refused() {
    for (codes, length, allowed) in [(b"\0\x7F\x40\0", 256, true), (b"\0\x7F\x80\0", 257, false)] {
        let banner = Track {
            number: 0xFFFF,
            mode: 6,
            flags: 2,
            packed: codes,
            middle: length,
            data: &vec![0; length],
        };
        let read = Archive::read(&archive(&[banner.write(), plain(7, &track(2))])).unwrap();
        assert_eq!(read.banner.is_some(), allowed);
    }
}
