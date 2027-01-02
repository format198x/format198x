//! Archives that Disk Masher itself made from our own disk. `fixtures/README.md` says how.

mod support;

use format198x_commodore_amiga_dms::{Archive, Error};
use support::{TRACK, disk};

const BANNER: &[u8] = b"Made for the format198x tests.\nNot a real disk.\n";

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("fixtures/", $name, ".dms")).as_slice()
    };
}

/// Checks that the archive holds these tracks of the disk, and no others.
#[track_caller]
fn assert_holds(archive: &Archive, tracks: impl IntoIterator<Item = usize>) {
    let tracks: Vec<usize> = tracks.into_iter().collect();
    let held = |track| tracks.contains(&track);
    let mut expected = disk();
    for (track, data) in expected.chunks_mut(TRACK).enumerate() {
        if !held(track) {
            data.fill(0);
        }
    }
    assert!(archive.disk == expected, "the disk isn't the same");
    let missing: Vec<u8> = (0..80).filter(|&track| !held(track.into())).collect();
    assert_eq!(archive.missing, missing);
}

#[test]
fn every_mode_unpacks_to_the_disk_it_was_made_from() {
    for (mode, archive, last) in [
        (0, fixture!("no-compression"), 1),
        (1, fixture!("simple"), 5),
        (2, fixture!("quick"), 5),
        (3, fixture!("medium"), 5),
        (4, fixture!("deep"), 5),
        (5, fixture!("heavy-1"), 5),
        (6, fixture!("heavy-2"), 5),
    ] {
        assert_eq!(archive[56 + 13], mode, "the first track's mode");
        let archive = Archive::read(archive).unwrap_or_else(|error| panic!("{mode}: {error}"));
        assert_holds(&archive, 0..=last);
        assert_eq!(archive.banner, None);
    }
}

#[test]
fn a_banner_is_read_and_is_no_part_of_the_disk() {
    let archive = Archive::read(fixture!("banner")).unwrap();
    assert_eq!(archive.banner.as_deref(), Some(BANNER));
    assert_holds(&archive, 78..=79);
}

#[test]
fn tracks_added_later_go_in_their_own_places() {
    // Its header still says it holds only tracks 0 and 1.
    let archive = Archive::read(fixture!("added")).unwrap();
    assert_holds(&archive, [0, 1, 4, 5]);
}

#[test]
fn an_encrypted_archive_needs_its_password() {
    let packed = fixture!("encrypted");
    assert_eq!(Archive::read(packed), Err(Error::Encrypted));
    assert_eq!(
        Archive::read_with_password(packed, b"Amiga501"),
        Err(Error::WrongPassword)
    );
    assert_holds(
        &Archive::read_with_password(packed, b"Amiga500").unwrap(),
        40..=42,
    );
}

#[test]
fn the_key_carries_on_from_the_banner_to_the_disk() {
    let packed = fixture!("banner-encrypted");
    let archive = Archive::read_with_password(packed, b"Amiga500").unwrap();
    assert_eq!(archive.banner.as_deref(), Some(BANNER));
    assert_holds(&archive, 78..=79);
    // The banner was all that depended on the password.
    let archive = Archive::read_with_password(packed, b"Amiga501").unwrap();
    assert_eq!(archive.banner, None);
    assert_holds(&archive, 78..=79);
}

#[test]
fn a_password_makes_no_difference_to_an_ordinary_archive() {
    let packed = fixture!("quick");
    assert_eq!(
        Archive::read_with_password(packed, b"Amiga500"),
        Archive::read(packed)
    );
}

#[test]
fn an_archive_cut_short_anywhere_is_refused() {
    let packed = fixture!("heavy-2");
    for length in (0..packed.len()).step_by(61) {
        assert!(Archive::read(&packed[..length]).is_err(), "{length}");
    }
}

/// Every byte is either a mark or covered by a checksum.
#[test]
fn a_changed_byte_is_noticed() {
    let packed = fixture!("heavy-1");
    for at in (0..packed.len()).step_by(37) {
        let mut changed = packed.to_vec();
        changed[at] ^= 0x10;
        assert!(Archive::read(&changed).is_err(), "{at}");
    }
}
