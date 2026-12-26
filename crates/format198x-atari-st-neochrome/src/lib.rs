//! Atari ST NEOchrome pictures.
//!
//! | Offset | Length | |
//! |---:|---:|---|
//! | 0 | 2 | always 0 |
//! | 2 | 2 | screen mode: 0 low, 1 medium, 2 high |
//! | 4 | 32 | 16 palette words, as the hardware registers hold them |
//! | 36 | 12 | a filename, which NEOchrome doesn't use |
//! | 48 | 2 | colour cycle: bit 15 set if valid, then the first and last registers in the low byte's halves |
//! | 50 | 2 | cycle speed: bit 15 set if valid, and a signed low byte |
//! | 52 | 2 | steps to show in a slideshow |
//! | 54 | 74 | canvas position and size, and reserved space |
//! | 128 | 32,000 | the screen |
//!
//! All words are big-endian. NEOchrome itself saved low resolution only.
//!
//! The format has no signature. A file that isn't a picture can pass
//! [`decode`] if its first two words and length happen to fit.

#![no_std]

extern crate alloc;

mod error;

use alloc::vec::Vec;

pub use error::Error;

/// The bytes before the screen.
pub const HEADER_LEN: usize = 128;
/// The bytes in an ST screen, in every mode.
pub const SCREEN_LEN: usize = 32_000;
/// The bytes in a picture.
pub const FILE_LEN: usize = HEADER_LEN + SCREEN_LEN;

/// The screen mode a picture was drawn for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// 320 by 200 in 16 colours.
    Low,
    /// 640 by 200 in four colours.
    Medium,
    /// 640 by 400 in black and white.
    High,
}

impl Resolution {
    fn from_word(word: u16) -> Option<Self> {
        match word {
            0 => Some(Self::Low),
            1 => Some(Self::Medium),
            2 => Some(Self::High),
            _ => None,
        }
    }

    /// Pixels across.
    #[must_use]
    pub fn width(self) -> usize {
        match self {
            Self::Low => 320,
            Self::Medium | Self::High => 640,
        }
    }

    /// Lines down.
    #[must_use]
    pub fn height(self) -> usize {
        match self {
            Self::Low | Self::Medium => 200,
            Self::High => 400,
        }
    }

    /// Bitplanes, which is bits a pixel.
    #[must_use]
    pub fn planes(self) -> usize {
        match self {
            Self::Low => 4,
            Self::Medium => 2,
            Self::High => 1,
        }
    }
}

/// A run of palette registers whose colours move round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    /// The first palette register, 0 to 15.
    pub first: u8,
    /// The last palette register, 0 to 15. It can come before the first.
    pub last: u8,
    /// Screen refreshes between steps. The colours move towards the first
    /// register if it is negative, and stay still if it is 0.
    pub speed: i8,
}

/// A NEOchrome picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neochrome {
    /// The screen mode.
    pub resolution: Resolution,
    /// The palette words as stored. Bits 0 to 2 are blue, 4 to 6 green and 8
    /// to 10 red. An STE adds bits 3, 7 and 11, each worth less than the other
    /// three; on an ST those and the top four bits mean nothing, and files
    /// hold junk there.
    ///
    /// High resolution uses one bit of it: bit 0 of the first word is set when
    /// pixels of 0 are white, and clear when they are black.
    pub palette: [u16; 16],
    /// The 32,000 bytes of the screen, as the ST's memory holds them.
    pub screen: Vec<u8>,
    /// The colour cycle, if the file marks both its range and speed valid.
    pub cycle: Option<Cycle>,
}

impl Neochrome {
    /// The palette register the pixel at `(x, y)` uses, or `None` outside the
    /// picture.
    #[must_use]
    pub fn colour_index(&self, x: usize, y: usize) -> Option<u8> {
        let (width, planes) = (self.resolution.width(), self.resolution.planes());
        if x >= width || y >= self.resolution.height() {
            return None;
        }
        // Each group of 16 pixels is one word from every plane in turn.
        let group = (y * width / 16 + x / 16) * planes * 2;
        (0..planes).try_fold(0, |index, plane| {
            let byte = self.screen.get(group + plane * 2 + x % 16 / 8)?;
            Some(index | (byte >> (7 - x % 8) & 1) << plane)
        })
    }

    /// Every pixel's palette register, a line at a time from the top.
    #[must_use]
    pub fn pixels(&self) -> Vec<u8> {
        (0..self.resolution.height())
            .flat_map(|y| (0..self.resolution.width()).map(move |x| (x, y)))
            .filter_map(|(x, y)| self.colour_index(x, y))
            .collect()
    }
}

/// Read a picture. Bytes after it are ignored.
///
/// # Errors
///
/// [`Error::NotNeochrome`] if the file doesn't start with 0 and a screen mode,
/// and [`Error::Truncated`] if it ends early.
pub fn decode(bytes: &[u8]) -> Result<Neochrome, Error> {
    let word = |at: usize| match bytes.get(at..at + 2) {
        Some(&[high, low]) => Some(u16::from_be_bytes([high, low])),
        _ => None,
    };
    if word(0) != Some(0) {
        return Err(Error::NotNeochrome);
    }
    let resolution = word(2)
        .and_then(Resolution::from_word)
        .ok_or(Error::NotNeochrome)?;
    let screen = bytes.get(HEADER_LEN..FILE_LEN).ok_or(Error::Truncated)?;
    let mut palette = [0; 16];
    for (i, entry) in palette.iter_mut().enumerate() {
        *entry = word(4 + i * 2).ok_or(Error::Truncated)?;
    }
    let valid = |at| word(at).filter(|word| word & 0x8000 != 0);
    let cycle = valid(48).zip(valid(50)).map(|(range, speed)| Cycle {
        first: (range >> 4 & 15) as u8,
        last: (range & 15) as u8,
        speed: speed.to_be_bytes()[1].cast_signed(),
    });
    Ok(Neochrome {
        resolution,
        palette,
        screen: screen.to_vec(),
        cycle,
    })
}
