//! Nintendo NES pattern, nametable and palette data, as arranged for the PPU.
//! See Ricoh's *RP2C02 Standard Development Specification* (KA-A002-B,
//! pp. 20–22) and NESdev's PPU pattern, attribute and palette tables.

#![no_std]

use core::fmt;

/// A tile as rows of palette indices, left to right.
pub type Tile = [[u8; 8]; 8];
/// One palette selector per 2×2 tiles, in reading order.
pub type PaletteRegions = [[u8; 16]; 15];
/// Four background palettes followed by four sprite palettes.
pub type Palettes = [[u8; 4]; 8];
/// Tile map and palette regions for one screen.
pub type Nametable = ([u8; 960], PaletteRegions);

/// An input cannot be written to the requested layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodeError {
    Pixel {
        row: usize,
        column: usize,
        value: u8,
    },
    TileNumber(u16),
    BlockPalette(u8),
    PaletteSelector {
        row: usize,
        column: usize,
        value: u8,
    },
    PaletteColour {
        slot: usize,
        index: usize,
        value: u8,
    },
    Backdrop {
        slot: usize,
        expected: u8,
        actual: u8,
    },
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Pixel { row, column, value } => write!(
                f,
                "tile pixel ({column}, {row}) has index {value}; expected 0–3"
            ),
            Self::TileNumber(value) => {
                write!(f, "nametable tile number {value} does not fit in one byte")
            }
            Self::BlockPalette(value) => write!(f, "block palette selector {value}; expected 0–3"),
            Self::PaletteSelector { row, column, value } => write!(
                f,
                "palette region ({column}, {row}) selects {value}; expected 0–3"
            ),
            Self::PaletteColour { slot, index, value } => write!(
                f,
                "palette {slot}, entry {index} has colour {value}; expected 0–63"
            ),
            Self::Backdrop {
                slot,
                expected,
                actual,
            } => write!(
                f,
                "palette {slot} has backdrop {actual}; expected {expected}"
            ),
        }
    }
}

impl core::error::Error for EncodeError {}

/// Encode one 2bpp pattern, all low-plane rows followed by all high-plane rows.
///
/// # Errors
///
/// Returns an error for the first pixel with an index above 3.
pub fn encode_tile(tile: &Tile) -> Result<[u8; 16], EncodeError> {
    let mut bytes = [0; 16];
    for (row, pixels) in tile.iter().enumerate() {
        for (column, &value) in pixels.iter().enumerate() {
            if value > 3 {
                return Err(EncodeError::Pixel { row, column, value });
            }
            let shift = 7 - column;
            bytes[row] |= (value & 1) << shift;
            bytes[8 + row] |= (value >> 1) << shift;
        }
    }
    Ok(bytes)
}

/// Decode one 2bpp pattern.
#[must_use]
pub fn decode_tile(bytes: &[u8; 16]) -> Tile {
    core::array::from_fn(|row| {
        core::array::from_fn(|column| {
            let shift = 7 - column;
            ((bytes[row] >> shift) & 1) | (((bytes[8 + row] >> shift) & 1) << 1)
        })
    })
}

/// Encode a tile number for the map part of a nametable.
///
/// # Errors
///
/// Returns an error if the tile number is above 255.
pub fn encode_map_entry(tile: u16) -> Result<u8, EncodeError> {
    u8::try_from(tile).map_err(|_| EncodeError::TileNumber(tile))
}

/// Encode the 64 bytes at the end of a nametable.
///
/// The last eight bytes have no bottom quadrants on a 240-line screen;
/// their high four bits are written as zero.
///
/// # Errors
///
/// Returns an error for the first region with a selector above 3.
pub fn encode_attributes(regions: &PaletteRegions) -> Result<[u8; 64], EncodeError> {
    let mut bytes = [0; 64];
    for (row, selectors) in regions.iter().enumerate() {
        for (column, &value) in selectors.iter().enumerate() {
            if value > 3 {
                return Err(EncodeError::PaletteSelector { row, column, value });
            }
            let (offset, shift) = attribute_field(row, column);
            bytes[offset] |= value << shift;
        }
    }
    Ok(bytes)
}

/// Decode the selectors for visible regions. Ignores the unused quadrants
/// below the last row.
#[must_use]
pub fn decode_attributes(bytes: &[u8; 64]) -> PaletteRegions {
    core::array::from_fn(|row| {
        core::array::from_fn(|column| {
            let (offset, shift) = attribute_field(row, column);
            (bytes[offset] >> shift) & 3
        })
    })
}

fn attribute_field(row: usize, column: usize) -> (usize, usize) {
    (row / 2 * 8 + column / 2, (row % 2 * 2 + column % 2) * 2)
}

/// Encode the 960 tile numbers and 64 attribute bytes of one nametable.
///
/// # Errors
///
/// Returns an error if a palette selector is outside 0–3.
pub fn encode_nametable(
    tiles: &[u8; 960],
    regions: &PaletteRegions,
) -> Result<[u8; 1024], EncodeError> {
    let mut bytes = [0; 1024];
    let (map, attributes) = bytes.split_at_mut(960);
    map.copy_from_slice(tiles);
    attributes.copy_from_slice(&encode_attributes(regions)?);
    Ok(bytes)
}

/// Decode the tile map and visible palette selectors from one nametable.
#[must_use]
pub fn decode_nametable(bytes: &[u8; 1024]) -> Nametable {
    let (map, attributes) = bytes.split_at(960);
    let mut tiles = [0; 960];
    let mut packed = [0; 64];
    tiles.copy_from_slice(map);
    packed.copy_from_slice(attributes);
    (tiles, decode_attributes(&packed))
}

/// Encode a full palette load in address order from $3F00 through $3F1F.
/// Slot zero of each group repeats the backdrop, so the mirror addresses
/// can be written in the same loop.
///
/// # Errors
///
/// Returns an error for an index above 63 or a mismatched backdrop.
pub fn encode_palettes(palettes: &Palettes) -> Result<[u8; 32], EncodeError> {
    let backdrop = palettes[0][0];
    for (slot, palette) in palettes.iter().enumerate() {
        for (index, &value) in palette.iter().enumerate() {
            if value > 0x3f {
                return Err(EncodeError::PaletteColour { slot, index, value });
            }
        }
        if palette[0] != backdrop {
            return Err(EncodeError::Backdrop {
                slot,
                expected: backdrop,
                actual: palette[0],
            });
        }
    }
    Ok(core::array::from_fn(|index| palettes[index / 4][index % 4]))
}

/// Read the eight declared groups in address order. This preserves every
/// input byte, including unused entries in a raw dump.
#[must_use]
pub fn decode_palettes(bytes: &[u8; 32]) -> Palettes {
    core::array::from_fn(|slot| core::array::from_fn(|entry| bytes[slot * 4 + entry]))
}

/// Encode the converter's block record, four tile numbers in reading order
/// then one palette selector. Games can include these bytes in their own tables.
///
/// # Errors
///
/// Returns an error if the palette selector is outside 0–3.
pub fn encode_block(tiles: [u8; 4], palette: u8) -> Result<[u8; 5], EncodeError> {
    if palette > 3 {
        return Err(EncodeError::BlockPalette(palette));
    }
    let [top_left, top_right, bottom_left, bottom_right] = tiles;
    Ok([top_left, top_right, bottom_left, bottom_right, palette])
}

/// Split a block record into its map entries and palette selector.
#[must_use]
pub fn decode_block(
    [top_left, top_right, bottom_left, bottom_right, palette]: [u8; 5],
) -> ([u8; 4], u8) {
    ([top_left, top_right, bottom_left, bottom_right], palette)
}
