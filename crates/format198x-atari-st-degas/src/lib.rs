//! Atari ST DEGAS and DEGAS Elite pictures.
//!
//! | Offset | Length | |
//! |---:|---:|---|
//! | 0 | 2 | screen mode: 0 low, 1 medium, 2 high; bit 15 set if compressed |
//! | 2 | 32 | 16 palette words, as the hardware registers hold them |
//! | 34 | 32,000, or less if compressed | the screen |
//! | after that | 32 | DEGAS Elite only: four colour cycles |
//!
//! All words are big-endian. A compressed screen holds each line's planes one
//! after another, and each plane's line is packed by itself with the run
//! lengths of IFF's ByteRun1.
//!
//! The formats have no signature. A file that isn't a picture can pass
//! [`decode`] if its first word and length happen to fit.

#![no_std]

extern crate alloc;

mod error;

use alloc::vec::Vec;

pub use error::Error;

/// The bytes before the screen.
pub const HEADER_LEN: usize = 34;
/// The bytes in an ST screen, in every mode.
pub const SCREEN_LEN: usize = 32_000;
/// The bytes DEGAS Elite adds after the screen.
pub const CYCLES_LEN: usize = 32;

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

/// Which way the colours in a [`Cycle`] move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Towards the first register.
    Left,
    /// The cycle is off.
    Off,
    /// Towards the last register.
    Right,
}

/// One of DEGAS Elite's four colour cycles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    /// The first palette register, 0 to 15.
    pub first: u8,
    /// The last palette register, 0 to 15. It can come before the first.
    pub last: u8,
    /// Which way the colours move, if they do.
    pub direction: Direction,
    /// The delay as stored, 0 to 128, where 128 is fastest.
    pub delay: u8,
}

impl Cycle {
    /// Sixtieths of a second between steps.
    #[must_use]
    pub fn sixtieths(&self) -> u8 {
        128 - self.delay.min(128)
    }
}

/// A DEGAS or DEGAS Elite picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Degas {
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
    /// DEGAS Elite's colour cycles, if the file has them.
    pub cycles: Option<[Cycle; 4]>,
    /// Whether the file was compressed.
    pub compressed: bool,
}

impl Degas {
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

/// Read a picture.
///
/// Bytes after the picture are ignored, because files that travelled by modem
/// are often padded.
///
/// # Errors
///
/// [`Error::NotDegas`] if the first word names no screen mode,
/// [`Error::Truncated`] if the file ends early, and [`Error::BadRun`] if a
/// compressed line overruns its end.
pub fn decode(bytes: &[u8]) -> Result<Degas, Error> {
    let mut header = bytes
        .as_chunks()
        .0
        .iter()
        .map(|&word| u16::from_be_bytes(word));
    let mode = header.next().ok_or(Error::NotDegas)?;
    let resolution = Resolution::from_word(mode & 0x7FFF).ok_or(Error::NotDegas)?;
    let mut palette = [0; 16];
    for entry in &mut palette {
        *entry = header.next().ok_or(Error::Truncated)?;
    }
    let body = bytes.get(HEADER_LEN..).ok_or(Error::Truncated)?;
    let compressed = mode & 0x8000 != 0;
    let (screen, rest) = if compressed {
        unpack(body, resolution)?
    } else {
        let (screen, rest) = body.split_at_checked(SCREEN_LEN).ok_or(Error::Truncated)?;
        (screen.to_vec(), rest)
    };
    Ok(Degas {
        resolution,
        palette,
        screen,
        cycles: cycles(rest),
        compressed,
    })
}

/// Unpack a screen, and give what follows it.
fn unpack(mut packed: &[u8], resolution: Resolution) -> Result<(Vec<u8>, &[u8]), Error> {
    let planes = resolution.planes();
    let row = resolution.width() / 8;
    let mut screen = alloc::vec![0; SCREEN_LEN];
    for line in screen.chunks_exact_mut(row * planes) {
        for plane in 0..planes {
            let mut at = 0;
            while at < row {
                let (&control, after) = packed.split_first().ok_or(Error::Truncated)?;
                let control = usize::from(control);
                // Up to 127, that many bytes and one more follow. From 129, the
                // next byte repeats 257 minus it times. 128 does nothing.
                let (count, run) = match control {
                    0..128 => (control + 1, false),
                    128 => (0, false),
                    _ => (257 - control, true),
                };
                let (data, after) = after
                    .split_at_checked(if run { 1 } else { count })
                    .ok_or(Error::Truncated)?;
                if at + count > row {
                    return Err(Error::BadRun);
                }
                for i in 0..count {
                    let x = at + i;
                    line[x / 2 * 2 * planes + plane * 2 + x % 2] = data[if run { 0 } else { i }];
                }
                at += count;
                packed = after;
            }
        }
    }
    Ok((screen, packed))
}

/// The cycles after the screen, or `None` if what's there can't be them.
fn cycles(bytes: &[u8]) -> Option<[Cycle; 4]> {
    let bytes = bytes.get(..CYCLES_LEN)?;
    let word = |table: usize, i: usize| {
        let at = table * 8 + i * 2;
        u16::from_be_bytes([bytes[at], bytes[at + 1]])
    };
    let within = |value: u16, most: u16| u8::try_from(value).ok().filter(|_| value <= most);
    let mut cycles = [Cycle {
        first: 0,
        last: 0,
        direction: Direction::Off,
        delay: 0,
    }; 4];
    for (i, cycle) in cycles.iter_mut().enumerate() {
        *cycle = Cycle {
            first: within(word(0, i), 15)?,
            last: within(word(1, i), 15)?,
            direction: match word(2, i) {
                0 => Direction::Left,
                1 => Direction::Off,
                2 => Direction::Right,
                _ => return None,
            },
            delay: within(word(3, i), 128)?,
        };
    }
    Some(cycles)
}
