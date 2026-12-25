//! Files on an MSX cassette, as the machine's own BASIC reads and writes them,
//! and the `.cas` images that hold them.
//!
//! A file is two or more records. The first gives its type and name, and the
//! rest hold its contents. A record is a leader tone, then bytes. Nothing on
//! the tape gives a record's length or checks its bytes, so the contents have
//! to say where they end.
//!
//! The layout is in the *MSX Technical Data Book* (Sony, 1984). The leader
//! lengths and the gap come from tapes an MSX ROM saved in MAME, which are
//! also this crate's test fixtures.
//!
//! This crate works in bytes. [`Speed`] and [`GAP_MS`] give what is needed to
//! turn them into sound.
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod cas;
mod file;

use core::fmt;

pub use cas::{CAS_SYNC, read_cas, write_cas};
pub use file::{CassetteFile, Contents, NAME_LENGTH, TEXT_RECORD_LENGTH};

/// The silence before each record, in milliseconds, as the ROM leaves it. The
/// motor starts here.
pub const GAP_MS: u16 = 1118;

/// The tone before a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leader {
    /// Before a file's first record.
    Long,
    /// Before each of the others.
    Short,
}

/// A leader and the bytes after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The tone before the bytes.
    pub leader: Leader,
    /// The bytes, without their start and stop bits.
    pub data: Vec<u8>,
}

/// How fast the tape runs. The BIOS times each leader as it reads, so it
/// accepts either speed without being told.
///
/// A one is two short waves, and a zero is one wave of twice the length. Each
/// byte is a zero, its bits from the lowest up, then two ones. A leader is all
/// short waves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    /// 1200 baud, the default.
    #[default]
    Baud1200,
    /// 2400 baud, as `CSAVE"name",2` writes. Not every tape deck can keep up.
    Baud2400,
}

impl Speed {
    /// Bits a second.
    #[must_use]
    pub const fn baud(self) -> u16 {
        match self {
            Self::Baud1200 => 1200,
            Self::Baud2400 => 2400,
        }
    }

    /// Half a short wave, in nanoseconds. Half a zero's wave is twice this.
    #[must_use]
    pub const fn half_wave_ns(self) -> u32 {
        1_000_000_000 / (self.baud() as u32 * 4)
    }

    /// Short waves in a leader, as the ROM writes them. The standard gives
    /// slightly more: 16,000 and 4,000 at 1200 baud, and twice that at 2400.
    #[must_use]
    pub const fn leader_waves(self, leader: Leader) -> u16 {
        match (self, leader) {
            (Self::Baud1200, Leader::Long) => 15_360,
            (Self::Baud1200, Leader::Short) => 3_840,
            (Self::Baud2400, Leader::Long) => 31_744,
            (Self::Baud2400, Leader::Short) => 7_936,
        }
    }
}

/// Why a file or an image could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes hold no `.cas` sync mark, so they are not a tape image.
    NotACas,
    /// A record holds the `.cas` sync mark, which an image can't show.
    SyncInData,
    /// The tape ends, or another file starts, before this file's contents.
    MissingContents,
    /// A machine-code file is shorter than its addresses say.
    ShortBinary {
        /// Bytes the addresses call for.
        expected: usize,
        /// Bytes in the record.
        found: usize,
    },
    /// A machine-code file ends before it starts.
    BadAddresses {
        /// Its first address.
        start: u16,
        /// Its last.
        end: u16,
    },
    /// A BASIC program's lines don't lead to its end, or it starts with the ten
    /// bytes that mark a name.
    BadProgram,
    /// A text file has no end mark (`$1A`), or one to be written holds one.
    BadText,
    /// The name is over six bytes.
    BadName(Vec<u8>),
    /// A machine-code file has no bytes.
    Empty,
    /// A machine-code file runs past `$FFFF`.
    TooLong(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotACas => write!(f, "no .cas sync mark found"),
            Self::SyncInData => write!(f, "the data holds the .cas sync mark"),
            Self::MissingContents => write!(f, "a file has a name but no contents"),
            Self::ShortBinary { expected, found } => {
                write!(f, "machine code should be {expected} bytes; found {found}")
            }
            Self::BadAddresses { start, end } => {
                write!(
                    f,
                    "machine code ends at {end:#06x}, before its start at {start:#06x}"
                )
            }
            Self::BadProgram => write!(f, "the bytes are not a stored BASIC program"),
            Self::BadText => write!(f, "text must have one end mark (0x1a), at its end"),
            Self::BadName(name) => write!(
                f,
                "a name can be {NAME_LENGTH} bytes; this has {}",
                name.len()
            ),
            Self::Empty => write!(f, "the file is empty"),
            Self::TooLong(n) => write!(f, "{n} bytes would run past 0xffff"),
        }
    }
}

impl core::error::Error for Error {}
