//! Header levels, names, dates and the variations real archivers write.

mod support;

use format198x_lha::{Archive, Error, Member, Method, Modified, is_lha, members};
use support::member;

fn first(archive: &[u8]) -> Member<'_> {
    let mut archive = Archive::parse(archive).expect("parses");
    archive.members.remove(0)
}

/// A level 0 header around the given name, and whatever follows it.
fn level_0(name: &[u8], rest: &[u8]) -> Vec<u8> {
    let mut fixed = b"-lh0-".to_vec();
    fixed.extend([0; 12]);
    fixed.extend([0x20, 0, name.len() as u8]);
    fixed.extend(name);
    fixed.extend(rest);
    let sum = fixed.iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
    [vec![fixed.len() as u8, sum], fixed].concat()
}

/// A level 2 header with the given extended headers.
fn level_2(os: u8, extended: &[&[u8]]) -> Vec<u8> {
    let mut fixed = b"-lh0-".to_vec();
    fixed.extend([0; 12]);
    fixed.extend([0x20, 2, 0, 0, os]);
    for block in extended {
        fixed.extend((block.len() as u16 + 2).to_le_bytes());
        fixed.extend(*block);
    }
    fixed.extend([0, 0]);
    let size = fixed.len() as u16 + 2;
    [size.to_le_bytes().to_vec(), fixed].concat()
}

#[test]
fn every_level_gives_the_same_details() {
    let mut archive = Vec::new();
    for level in 0..=2 {
        archive.extend(member(level, "-lh5-", "Music/Songs/tune.mod", b"M.K."));
    }
    archive.push(0);
    archive.extend(b"anything after the end is ignored");
    assert!(is_lha(&archive));
    let archive = Archive::parse(&archive).expect("parses");
    assert_eq!(archive.members.len(), 3);
    for (level, file) in archive.members.iter().enumerate() {
        assert_eq!(usize::from(file.level), level);
        assert_eq!(file.path, b"Music/Songs/tune.mod");
        assert_eq!(file.safe_path(), Some(&b"Music/Songs/tune.mod"[..]));
        assert_eq!((file.size, file.method), (4, Method::Lh5));
        assert_eq!(file.unpack(100).expect("unpacks"), b"M.K.");
        let modified = if level == 2 {
            Modified::Unix(676_298_096)
        } else {
            Modified::Dos {
                time: 12 << 11 | 34 << 5 | 28,
                date: 11 << 9 | 6 << 5 | 7,
            }
        };
        assert_eq!(file.modified, Some(modified));
    }
}

#[test]
fn folders_are_told_apart_from_files() {
    let archive = member(1, "-lhd-", "Empty/", b"");
    let folder = first(&archive);
    assert!(folder.is_folder());
    assert_eq!(folder.path, b"Empty/");
    assert_eq!(folder.safe_path(), Some(&b"Empty"[..]));
    assert_eq!(folder.unpack(0), Ok(Vec::new()));
}

#[test]
fn an_amiga_comment_follows_the_name() {
    let archive = level_0(b"Readme\0Read this first", &[0, 0]);
    let file = first(&archive);
    assert_eq!(file.path, b"Readme");
    assert_eq!(file.comment.as_deref(), Some(&b"Read this first"[..]));
}

#[test]
fn the_oldest_headers_have_no_crc() {
    let archive = level_0(b"old", &[]);
    let file = first(&archive);
    assert_eq!((file.crc, file.os), (None, None));
    assert_eq!(file.unpack(0), Ok(Vec::new()));
}

/// LHA for OS-9/68K doesn't count the size field, and may pad with a byte.
#[test]
fn os_9_68k_headers_are_two_bytes_longer_than_they_say() {
    let mut archive = level_2(b'K', &[b"\x01first"]);
    archive[0] -= 1;
    archive.push(0);
    archive.extend(member(2, "-lh0-", "second", b"2"));
    let archive = Archive::parse(&archive).expect("parses");
    let names: Vec<_> = archive.members.iter().map(|m| m.path.as_slice()).collect();
    assert_eq!(names, [&b"first"[..], b"second"]);
}

#[test]
fn sizes_over_4_gb_come_from_their_own_header() {
    let mut sizes = vec![0x42];
    sizes.extend(3u64.to_le_bytes());
    sizes.extend((5u64 << 30).to_le_bytes());
    let mut archive = level_2(b'A', &[b"\x01big", &sizes]);
    archive.extend(b"abc");
    let file = first(&archive);
    assert_eq!((file.size, file.packed), (5 << 30, &b"abc"[..]));
    assert_eq!(file.unpack(1 << 20), Err(Error::TooLarge { size: 5 << 30 }));
}

#[test]
fn paths_that_leave_the_folder_are_not_safe() {
    for name in [
        "",
        "/etc/passwd",
        "../up",
        "a/../../up",
        "a//b",
        ".",
        "./a",
        "DH0:c/dir",
        "C:\\DOS",
        "bell\x07",
    ] {
        let archive = level_0(name.as_bytes(), &[0, 0]);
        assert_eq!(first(&archive).safe_path(), None, "{name:?}");
    }
    for name in ["a", "a/b", "a\\b", "..a", "a b/c.d"] {
        let archive = level_0(name.as_bytes(), &[0, 0]);
        assert!(first(&archive).safe_path().is_some(), "{name:?}");
    }
}

#[test]
fn bad_headers_say_what_is_wrong() {
    let parse = |data: &[u8]| Archive::parse(data).expect_err("refused");
    assert_eq!(parse(b""), Error::NotLha);
    assert_eq!(
        parse(b"PK\x03\x04 and a good deal more than that"),
        Error::NotLha
    );

    let good = member(1, "-lh0-", "folder/name", b"data");
    let mut bad = good.clone();
    bad[1] ^= 1;
    assert_eq!(parse(&bad), Error::BadHeaderChecksum);
    assert_eq!(parse(&good[..good.len() - 1]), Error::Truncated);

    let mut bad = member(2, "-lh0-", "name", b"data");
    bad[8] ^= 1;
    assert_eq!(parse(&bad), Error::BadHeaderChecksum);

    let mut bad = good;
    bad[20] = 3;
    assert_eq!(parse(&bad), Error::UnsupportedLevel(3));
}

#[test]
fn files_before_the_damage_can_still_be_read() {
    let mut archive = member(0, "-lh0-", "good", b"1");
    archive.extend(&member(0, "-lh0-", "cut", b"22")[..20]);
    let read: Vec<_> = members(&archive).collect();
    assert_eq!(read.len(), 2);
    assert_eq!(read[0].as_ref().expect("the first file").path, b"good");
    assert_eq!(read[1], Err(Error::Truncated));
}
