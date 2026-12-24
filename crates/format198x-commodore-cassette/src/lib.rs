//! Program files on a Commodore 64 or VIC-20 cassette, as the KERNAL reads and
//! writes them. The two machines differ only in how long the pulses are.
//!
//! A program is two blocks: a 192-byte header, which gives its name and
//! addresses, and the program itself. The KERNAL writes each block twice, so
//! that a load can survive damage to one copy.
//!
//! On tape a block is a run of pulses of three lengths. A leader of short
//! pulses comes first, then the bytes. Each byte is a long and a medium pulse,
//! eight bits from the lowest up, and a parity bit that makes the number of
//! ones odd. A zero is a short pulse and a medium one, and a one is the other
//! way round. Nine bytes that count down come before the data, and a checksum
//! after it.
//!
//! The layout is described in *COMPUTE!'s VIC-20 and Commodore 64 Tool Kit:
//! Kernal* (1984). The leader and gap lengths and the pulse timings are from
//! programs the C64 and VIC-20 ROMs saved in MAME, two of which are this
//! crate's test fixtures.
//!
//! This crate works in pulse lengths, counted in cycles of the machine's clock.
//! That is what a `.tap` image holds.

#![warn(missing_docs)]

mod block;
mod program;

pub use block::{Block, Copy};
pub use program::{HEADER_LENGTH, NAME_LENGTH, Program, ProgramKind};

use core::fmt;

/// Short pulses before a header.
pub const HEADER_LEADER: usize = 27_136;

/// Short pulses before a program.
pub const PROGRAM_LEADER: usize = 5_376;

/// Short pulses between the two copies of a block.
pub const COPY_LEADER: usize = 79;

/// How long each pulse is, in cycles of the machine's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    /// A short pulse.
    pub short: u32,
    /// A medium pulse.
    pub medium: u32,
    /// A long pulse.
    pub long: u32,
    /// The silence after each pair of copies, while the motor stops and starts.
    pub gap: u32,
}

impl Timing {
    /// What a PAL C64 ROM writes. The pulses are rounded to the 8 cycles that
    /// one byte of a `.tap` counts in; the ROM's average 379, 530 and 700.
    pub const C64_PAL: Self = Self {
        short: 376,
        medium: 528,
        long: 696,
        gap: 327_120,
    };

    /// What a VIC-20 ROM writes, rounded the same way. The European and American
    /// ROMs count the same cycles, and average 353, 504 and 665. This gap is the
    /// European one.
    pub const VIC_20: Self = Self {
        short: 352,
        medium: 504,
        long: 664,
        gap: 391_736,
    };
}

/// Why a program could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The name is over 187 bytes, or ends in a space, which is the padding.
    BadName(Vec<u8>),
    /// The program holds no bytes.
    Empty,
    /// The program runs past the end of the 64 KB address space.
    TooLong(usize),
    /// Neither copy of a block is intact.
    Damaged {
        /// Which pair of copies, from 0.
        block: usize,
    },
    /// A header is not followed by its program.
    MissingProgram {
        /// The header's name.
        name: Vec<u8>,
    },
    /// A program is not the length its header gives.
    WrongLength {
        /// Bytes the header promises.
        expected: usize,
        /// Bytes on the tape.
        found: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName(name) => write!(
                f,
                "name \"{}\" is over {NAME_LENGTH} bytes or ends in a space",
                name.escape_ascii()
            ),
            Self::Empty => write!(f, "the program is empty"),
            Self::TooLong(n) => write!(f, "{n} bytes run past the end of 64 KB"),
            Self::Damaged { block } => write!(f, "both copies of block {block} are damaged"),
            Self::MissingProgram { name } => write!(
                f,
                "the header for \"{}\" has no program after it",
                name.escape_ascii()
            ),
            Self::WrongLength { expected, found } => {
                write!(f, "the program should be {expected} bytes; found {found}")
            }
        }
    }
}

impl core::error::Error for Error {}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
