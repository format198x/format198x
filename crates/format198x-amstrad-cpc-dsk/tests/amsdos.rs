//! The writer against a disk the CPC6128's own AMSDOS wrote.

use format198x_amstrad_cpc_dsk::amsdos::{Contents, File, HEADER_LENGTH, Header, master};
use format198x_amstrad_cpc_dsk::parse;

/// The directory and files of a disk AMSDOS wrote; see `fixtures/README.md`.
const ROM: &[u8] = include_bytes!("fixtures/amsdos-rom.data");

const BLOCK: usize = 1024;

/// The disk's sectors in number order.
fn volume(image: &[u8]) -> Vec<u8> {
    let disk = parse(image).expect("parses");
    assert_eq!((disk.sides, disk.tracks_per_side), (1, 40));
    (0..40)
        .flat_map(|track| (0xc1..=0xc9).map(move |id| (track, id)))
        .flat_map(|(track, id)| disk.sector(track, 0, id).expect("a sector").data.clone())
        .collect()
}

/// A file's bytes in the ROM's disk, which starts at `block`.
fn rom(block: usize, skip: usize, length: usize) -> &'static [u8] {
    &ROM[block * BLOCK + skip..][..length]
}

#[test]
fn files_are_laid_out_as_amsdos_lays_them_out() {
    let files = [
        ("TOKENS.BAS", Contents::Basic(rom(2, HEADER_LENGTH, 38))),
        ("PLAIN", Contents::Text(rom(3, 0, 36))),
        (
            "ORACLE.BIN",
            Contents::Binary {
                data: rom(4, HEADER_LENGTH, 2500),
                load: 0x4000,
                entry: 0x4003,
            },
        ),
        (
            "BIG.BIN",
            Contents::Binary {
                data: rom(7, HEADER_LENGTH, 20000),
                load: 0x4000,
                entry: 0,
            },
        ),
    ]
    .map(|(name, contents)| File { name, contents });
    let ours = volume(&master(&files).expect("masters"));

    // The whole directory, unused entries included.
    assert_eq!(ours[..2 * BLOCK], ROM[..2 * BLOCK]);
    // The ROM leaves whatever was in its buffer after byte 68 of a header.
    for (block, length) in [(2, 38), (4, 2500), (7, 20000)] {
        assert_eq!(ours[block * BLOCK..][..69], *rom(block, 0, 69), "header");
        assert_eq!(
            ours[block * BLOCK + HEADER_LENGTH..][..=length],
            *rom(block, HEADER_LENGTH, length + 1),
            "data and its end marker"
        );
    }
    assert_eq!(ours[3 * BLOCK..][..37], *rom(3, 0, 37));
}

#[test]
fn a_data_disk_is_numbered_from_c1_and_interleaved() {
    let image = master(&[text("A", b"1")]).expect("masters");
    let disk = parse(&image).expect("parses");
    for (number, track) in disk.tracks[0].iter().enumerate() {
        let ids: Vec<u8> = track.sectors.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            [0xc1, 0xc6, 0xc2, 0xc7, 0xc3, 0xc8, 0xc4, 0xc9, 0xc5],
            "track {number}"
        );
    }
}

fn text<'a>(name: &'a str, data: &'a [u8]) -> File<'a> {
    let contents = Contents::Text(data);
    File { name, contents }
}

#[test]
fn a_disk_holds_178_kilobytes_and_64_files() {
    // The end marker takes the last byte.
    let most = vec![b'x'; 178 * BLOCK - 1];
    assert!(master(&[text("FULL", &most)]).is_ok());
    let more = vec![b'x'; 178 * BLOCK];
    assert!(master(&[text("FULL", &more)]).is_err());
    let names: Vec<String> = (0..65).map(|n| format!("F{n}")).collect();
    let files: Vec<File<'_>> = names.iter().map(|n| text(n, b"1")).collect();
    assert!(master(&files[..64]).is_ok());
    assert!(master(&files).is_err());
}

#[test]
fn files_the_cpc_could_not_use_are_refused() {
    let refused = |files: &[File<'_>]| master(files).expect_err("refused");
    assert!(refused(&[]).contains("at least one"));
    for name in [
        "",
        "lower",
        "TOOLONGNAME",
        "A.",
        "A.B.C",
        "A B",
        "A*",
        "\u{e9}",
    ] {
        assert!(refused(&[text(name, b"1")]).contains("filename"), "{name}");
    }
    assert!(master(&[text("A-1!.$$$", b"1")]).is_ok());
    assert!(refused(&[text("A", b"1"), text("A", b"2")]).contains("duplicate filename: A"));
    assert!(refused(&[text("A.TXT", b"")]).contains("empty file: A.TXT"));
    let binary = |data, load| File {
        name: "A.BIN",
        contents: Contents::Binary {
            data,
            load,
            entry: load,
        },
    };
    assert!(master(&[binary(&[1], 0xffff)]).is_ok());
    assert!(refused(&[binary(&[1, 2], 0xffff)]).contains("past the end of memory"));
}

/// The fields and the checksum, against CPCEMU documentation 7.7.3.
#[test]
fn a_header_is_written_as_given() {
    let header = Header {
        name: *b"GAME    BIN",
        file_type: 2,
        load: 0x8000,
        length: 0x0103,
        entry: 0x8001,
    }
    .encode();
    assert_eq!(&header[..12], b"\0GAME    BIN");
    assert_eq!(header[18], 2);
    assert_eq!(&header[21..28], &[0x00, 0x80, 0, 0x03, 0x01, 0x01, 0x80]);
    assert_eq!(&header[64..67], &[0x03, 0x01, 0]);
    let sum: u16 = header[..67].iter().map(|byte| u16::from(*byte)).sum();
    assert_eq!(header[67..69], sum.to_le_bytes());
    assert!(header[69..].iter().all(|byte| *byte == 0));
}
