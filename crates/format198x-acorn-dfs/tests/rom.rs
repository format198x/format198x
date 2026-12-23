//! A disc the DFS ROM itself wrote, read by this crate and written back.

use format198x_acorn_dfs::{Boot, EIGHTY_TRACKS, File, Side};

const DISC: &[u8] = include_bytes!("fixtures/rom-disc.ssd");

fn expected() -> Side {
    let bytes = |length: u32, step: u32, modulus: u32| {
        (0..length).map(|i| (i * step % modulus) as u8).collect()
    };
    Side {
        title: b"ORACLE DISC".to_vec(),
        cycle: 0x05,
        boot: Boot::Run,
        sectors: EIGHTY_TRACKS,
        files: vec![
            File {
                directory: b'$',
                name: b"HELLO".to_vec(),
                load_address: 0x1900,
                execution_address: 0x1900,
                locked: true,
                data: bytes(0x123, 7, 251),
            },
            File {
                directory: b'A',
                name: b"SECOND".to_vec(),
                load_address: 0xffff_3000,
                execution_address: 0xffff_3003,
                locked: false,
                data: bytes(0x1234, 11, 253),
            },
        ],
    }
}

#[test]
fn reads_what_the_rom_was_told_to_save() {
    assert_eq!(Side::read(DISC), Ok(expected()));
}

#[test]
fn writes_the_catalogue_and_files_where_the_rom_did() {
    let written = expected().write().expect("writes");
    assert_eq!(written.len(), 204_800);
    assert_eq!(written[..512], DISC[..512], "the catalogue");
    // The ROM leaves whatever was in memory after a file's last byte.
    let (hello, second) = (0x200..0x200 + 0x123, 0x400..0x400 + 0x1234);
    assert_eq!(written[hello.clone()], DISC[hello]);
    assert_eq!(written[second.clone()], DISC[second]);
}
