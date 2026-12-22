#![allow(clippy::unwrap_used)]

use format198x_nintendo_nes_tiles::{
    EncodeError, Tile, decode_attributes, decode_block, decode_nametable, decode_palettes,
    decode_tile, encode_attributes, encode_block, encode_map_entry, encode_nametable,
    encode_palettes, encode_tile,
};

#[test]
fn chr_uses_two_complete_planes_with_the_left_pixel_in_bit_seven() {
    let pixels: Tile = [
        [0, 1, 2, 3, 0, 1, 2, 3],
        [3, 2, 1, 0, 3, 2, 1, 0],
        [1, 0, 0, 0, 0, 0, 0, 2],
        [0; 8],
        [1; 8],
        [2; 8],
        [3; 8],
        [2, 0, 0, 0, 0, 0, 0, 1],
    ];
    let golden = [
        0x55, 0xaa, 0x80, 0x00, 0xff, 0x00, 0xff, 0x01, 0x33, 0xcc, 0x01, 0x00, 0x00, 0xff, 0xff,
        0x80,
    ];
    assert_eq!(encode_tile(&pixels).unwrap(), golden);
    assert_eq!(decode_tile(&golden), pixels);
    assert_eq!(
        encode_tile(&[[4; 8]; 8]),
        Err(EncodeError::Pixel {
            row: 0,
            column: 0,
            value: 4
        })
    );
}

#[test]
fn nametable_keeps_the_half_height_bottom_attribute_row() {
    let mut regions = [[0; 16]; 15];
    regions[0][..2].copy_from_slice(&[0, 1]);
    regions[1][..2].copy_from_slice(&[2, 3]);
    regions[13][14..].copy_from_slice(&[3, 2]);
    regions[14][..2].copy_from_slice(&[3, 1]);
    regions[14][14..].copy_from_slice(&[2, 3]);

    let mut attributes = [0; 64];
    attributes[0] = 0xe4;
    attributes[55] = 0xb0;
    attributes[56] = 0x07;
    attributes[63] = 0x0e;
    assert_eq!(encode_attributes(&regions).unwrap(), attributes);
    assert_eq!(decode_attributes(&attributes), regions);
    let mut unused_quadrants = attributes;
    unused_quadrants[63] |= 0xf0;
    assert_eq!(decode_attributes(&unused_quadrants), regions);

    let mut tiles = [0; 960];
    tiles[0] = encode_map_entry(0x80).unwrap();
    tiles[959] = encode_map_entry(0xff).unwrap();
    assert_eq!(encode_map_entry(0x100), Err(EncodeError::TileNumber(0x100)));
    let encoded = encode_nametable(&tiles, &regions).unwrap();
    assert_eq!(encoded[..960], tiles);
    assert_eq!(encoded[960..], attributes);
    assert_eq!(decode_nametable(&encoded), (tiles, regions));
    regions[14][15] = 4;
    assert_eq!(
        encode_attributes(&regions),
        Err(EncodeError::PaletteSelector {
            row: 14,
            column: 15,
            value: 4
        })
    );
}

#[test]
fn palette_upload_repeats_the_backdrop_in_vram_order() {
    let palettes = [
        [0x21, 0x01, 0x02, 0x03],
        [0x21, 0x05, 0x06, 0x07],
        [0x21, 0x09, 0x0a, 0x0b],
        [0x21, 0x0d, 0x0e, 0x0f],
        [0x21, 0x11, 0x12, 0x13],
        [0x21, 0x15, 0x16, 0x17],
        [0x21, 0x19, 0x1a, 0x1b],
        [0x21, 0x1d, 0x1e, 0x3f],
    ];
    let golden = [
        0x21, 0x01, 0x02, 0x03, 0x21, 0x05, 0x06, 0x07, 0x21, 0x09, 0x0a, 0x0b, 0x21, 0x0d, 0x0e,
        0x0f, 0x21, 0x11, 0x12, 0x13, 0x21, 0x15, 0x16, 0x17, 0x21, 0x19, 0x1a, 0x1b, 0x21, 0x1d,
        0x1e, 0x3f,
    ];
    assert_eq!(encode_palettes(&palettes).unwrap(), golden);
    assert_eq!(decode_palettes(&golden), palettes);
    let mut invalid = palettes;
    invalid[4][0] = 0x20;
    assert_eq!(
        encode_palettes(&invalid),
        Err(EncodeError::Backdrop {
            slot: 4,
            expected: 0x21,
            actual: 0x20
        })
    );
    invalid[4][0] = 0x21;
    invalid[7][3] = 0x40;
    assert_eq!(
        encode_palettes(&invalid),
        Err(EncodeError::PaletteColour {
            slot: 7,
            index: 3,
            value: 0x40
        })
    );
}

#[test]
fn block_is_four_tiles_followed_by_the_palette() {
    let tiles = [0x80, 0xff, 0x20, 0x01];
    let golden = [0x80, 0xff, 0x20, 0x01, 0x03];
    assert_eq!(encode_block(tiles, 3).unwrap(), golden);
    assert_eq!(decode_block(golden), (tiles, 3));
    assert_eq!(encode_block(tiles, 4), Err(EncodeError::BlockPalette(4)));
}
