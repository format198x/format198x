//! Sega Master System Mode 4 patterns and name-table entries.
//! See Sega's *Software Reference Manual for the Sega Mark III* (1986),
//! VDP pattern generator and pattern name tables.

#![no_std]

use core::fmt;

/// One pattern as rows of 4-bit palette indices, left to right.
pub type Tile = [[u8; 8]; 8];

/// Input exceeds the range of a Mode 4 field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodeError {
    Pixel {
        row: usize,
        column: usize,
        value: u8,
    },
    TileNumber(u16),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Pixel { row, column, value } => write!(
                f,
                "tile pixel ({column}, {row}) has index {value}; expected 0–15"
            ),
            Self::TileNumber(value) => write!(
                f,
                "name table tile number {value} does not fit in nine bits"
            ),
        }
    }
}

impl core::error::Error for EncodeError {}

/// Encode an 8×8 pattern with four plane bytes per row, low plane first.
///
/// # Errors
///
/// Returns an error for the first pixel with an index above 15.
pub fn encode_tile(tile: &Tile) -> Result<[u8; 32], EncodeError> {
    let mut bytes = [0; 32];
    for (row, pixels) in tile.iter().enumerate() {
        for (column, &value) in pixels.iter().enumerate() {
            if value > 15 {
                return Err(EncodeError::Pixel { row, column, value });
            }
            for (plane, byte) in bytes[row * 4..][..4].iter_mut().enumerate() {
                *byte |= ((value >> plane) & 1) << (7 - column);
            }
        }
    }
    Ok(bytes)
}

/// Decode an interleaved Mode 4 pattern.
#[must_use]
pub fn decode_tile(bytes: &[u8; 32]) -> Tile {
    core::array::from_fn(|row| {
        core::array::from_fn(|column| {
            let shift = 7 - column;
            let mut value = 0;
            for (plane, byte) in bytes[row * 4..][..4].iter().enumerate() {
                value |= ((byte >> shift) & 1) << plane;
            }
            value
        })
    })
}

/// A Mode 4 background name-table entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapEntry {
    pub tile: u16,
    pub flip_horizontal: bool,
    pub flip_vertical: bool,
    pub second_palette: bool,
    pub priority: bool,
}

impl MapEntry {
    /// Write the two bytes in VRAM order.
    ///
    /// # Errors
    ///
    /// Returns an error for a pattern number above 511.
    pub fn encode(self) -> Result<[u8; 2], EncodeError> {
        if self.tile > 0x01ff {
            return Err(EncodeError::TileNumber(self.tile));
        }
        let word = self.tile
            | (u16::from(self.flip_horizontal) << 9)
            | (u16::from(self.flip_vertical) << 10)
            | (u16::from(self.second_palette) << 11)
            | (u16::from(self.priority) << 12);
        Ok(word.to_le_bytes())
    }

    /// Read an entry, ignoring the three unused high bits.
    #[must_use]
    pub fn decode(bytes: [u8; 2]) -> Self {
        let word = u16::from_le_bytes(bytes);
        Self {
            tile: word & 0x01ff,
            flip_horizontal: word & 0x0200 != 0,
            flip_vertical: word & 0x0400 != 0,
            second_palette: word & 0x0800 != 0,
            priority: word & 0x1000 != 0,
        }
    }
}
