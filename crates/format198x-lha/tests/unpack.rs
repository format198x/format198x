//! Every method unpacks what the tests' own packer packs.

mod support;

use format198x_lha::{Archive, Error, Method};
use support::{member, samples};

const METHODS: [&str; 6] = ["-lh0-", "-lh1-", "-lh4-", "-lh5-", "-lh6-", "-lh7-"];

#[test]
fn every_method_gives_the_file_back() {
    std::thread::scope(|scope| {
        for id in METHODS {
            scope.spawn(move || {
                for (name, data) in samples() {
                    let archive = member(1, id, name, &data);
                    let archive = Archive::parse(&archive).expect("parses");
                    let file = &archive.members[0];
                    assert_eq!(file.method.to_string(), id);
                    assert!(file.unpack(1 << 20) == Ok(data), "{id} {name}");
                }
            });
        }
    });
}

#[test]
fn a_file_over_the_limit_is_refused_before_it_is_unpacked() {
    let archive = member(0, "-lh5-", "a", &[7; 5000]);
    let archive = Archive::parse(&archive).expect("parses");
    let file = &archive.members[0];
    assert_eq!(file.unpack(4999), Err(Error::TooLarge { size: 5000 }));
    assert!(file.unpack(5000).is_ok());
}

#[test]
fn a_wrong_crc_is_reported() {
    let mut archive = member(0, "-lh0-", "a", b"hello");
    *archive.last_mut().expect("data") = b'!';
    let archive = Archive::parse(&archive).expect("parses");
    assert!(matches!(
        archive.members[0].unpack(100),
        Err(Error::BadCrc { .. })
    ));
}

#[test]
fn other_methods_are_listed_and_named() {
    let mut archive = member(2, "-lh0-", "old.bin", b"hello");
    archive[2..7].copy_from_slice(b"-lzs-");
    // Changing the method breaks the header's CRC, so drop that block: the
    // size that leads to it becomes the end of the chain.
    let end = usize::from(archive[0]);
    archive[end - 7] = 0;
    let archive = Archive::parse(&archive).expect("parses");
    let file = &archive.members[0];
    assert_eq!(file.path, b"old.bin");
    assert_eq!(file.method, Method::Other(*b"-lzs-"));
    let error = file.unpack(100).expect_err("not supported");
    assert_eq!(
        error.to_string(),
        "LHA packing method -lzs- is not supported"
    );
}

/// Damage must never panic, hang or unpack to the wrong length.
#[test]
fn damaged_archives_give_errors() {
    let text = &samples()[5].1[..3000];
    std::thread::scope(|scope| {
        for id in METHODS {
            scope.spawn(move || {
                for level in 0..=2 {
                    let whole = member(level, id, "folder/name", text);
                    for at in 0..whole.len() {
                        let short = Archive::parse(&whole[..at]);
                        assert!(short.is_err(), "{id} level {level} cut at {at}");
                        for flip in [0x01, 0x80, 0xFF] {
                            let mut bad = whole.clone();
                            bad[at] ^= flip;
                            for file in format198x_lha::members(&bad).flatten() {
                                if let Ok(data) = file.unpack(1 << 16) {
                                    assert_eq!(data.len() as u64, file.size);
                                }
                            }
                        }
                    }
                }
            });
        }
    });
}
