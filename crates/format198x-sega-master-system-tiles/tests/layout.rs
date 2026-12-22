#![allow(clippy::unwrap_used)]

use format198x_sega_master_system_tiles::{EncodeError, MapEntry, decode_tile, encode_tile};

#[test]
fn mode_four_interleaves_four_plane_bytes_per_row() {
    let tile = [
        [1, 2, 4, 8, 0, 0, 0, 15],
        [15, 0, 0, 0, 8, 4, 2, 1],
        [0; 8],
        [1; 8],
        [2; 8],
        [4; 8],
        [8; 8],
        [15; 8],
    ];
    let golden = [
        0x81, 0x41, 0x21, 0x11, 0x81, 0x82, 0x84, 0x88, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff,
    ];
    assert_eq!(encode_tile(&tile).unwrap(), golden);
    assert_eq!(decode_tile(&golden), tile);
    assert_eq!(
        encode_tile(&[[16; 8]; 8]),
        Err(EncodeError::Pixel {
            row: 0,
            column: 0,
            value: 16
        })
    );
}

#[test]
fn name_table_entry_is_little_endian_and_preserves_each_flag() {
    let base = MapEntry {
        tile: 0x1a5,
        flip_horizontal: false,
        flip_vertical: false,
        second_palette: false,
        priority: false,
    };
    let cases = [
        (base, 0x01),
        (
            MapEntry {
                flip_horizontal: true,
                ..base
            },
            0x03,
        ),
        (
            MapEntry {
                flip_vertical: true,
                ..base
            },
            0x05,
        ),
        (
            MapEntry {
                second_palette: true,
                ..base
            },
            0x09,
        ),
        (
            MapEntry {
                priority: true,
                ..base
            },
            0x11,
        ),
    ];
    for (entry, high_byte) in cases {
        let golden = [0xa5, high_byte];
        assert_eq!(entry.encode().unwrap(), golden);
        assert_eq!(MapEntry::decode(golden), entry);
        assert_eq!(MapEntry::decode([0xa5, high_byte | 0xe0]), entry);
    }
    assert_eq!(
        MapEntry {
            tile: 0x200,
            ..base
        }
        .encode(),
        Err(EncodeError::TileNumber(0x200))
    );
}
