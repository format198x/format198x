//! Files on an Amstrad CPC cassette, as the CPC's own firmware reads and
//! writes them.
//!
//! A file is a run of blocks of up to 2048 bytes. Each block is two records:
//! a header, then the data. A record is a leader, a sync byte that says which
//! kind it is, 256-byte segments that each end in a CRC, and a trailer. The
//! layout is in Amstrad's *CPC464 Firmware* manual (1984), sections 8.1 to
//! 8.4. The trailer's length and the two gaps come from tapes a CPC464 ROM
//! saved in MAME, which are also this crate's test fixtures.
//!
//! This crate works in bytes. [`Speed`], [`LEADER_ONES`] and the gaps give
//! what is needed to turn them into pulses, or into blocks of a `.cdt` image.

#![warn(missing_docs)]

mod file;
mod record;

pub use file::{BLOCK_LENGTH, CassetteFile, FileType, HEADER_LENGTH, Header, NAME_LENGTH};
pub use record::{Record, RecordKind, SEGMENT_LENGTH};

use core::fmt;

/// One bits in the leader before every record. A single zero bit follows
/// them, then the sync byte.
pub const LEADER_ONES: u16 = 2048;

/// Silence between a block's header and its data, in milliseconds, as the
/// CPC464 ROM leaves it.
pub const RECORD_GAP_MS: u16 = 15;

/// Silence after each block, in milliseconds, as the CPC464 ROM leaves it.
/// The motor stops and starts here.
pub const BLOCK_GAP_MS: u16 = 2670;

/// How fast the firmware writes. It times each leader as it reads, so it
/// accepts either speed without being told.
///
/// A bit is one cycle, low then high for the same time, and a one lasts twice
/// as long as a zero. These are the plain lengths: the ROM lengthens ones and
/// shortens zeros a little as it records, to allow for the cassette circuit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    /// 1000 baud on average, the firmware's default (`SPEED WRITE 0`).
    #[default]
    Baud1000,
    /// 2000 baud on average (`SPEED WRITE 1`).
    Baud2000,
}

impl Speed {
    /// Bits a second, taking ones and zeros as equally common.
    #[must_use]
    pub const fn baud(self) -> u16 {
        match self {
            Self::Baud1000 => 1000,
            Self::Baud2000 => 2000,
        }
    }

    /// Half a zero bit, in nanoseconds: a third of the average bit. Half a one
    /// bit is twice this.
    #[must_use]
    pub const fn half_zero_ns(self) -> u32 {
        1_000_000_000 / (self.baud() as u32 * 3)
    }
}

/// Why a record or file could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes hold no whole segment.
    TooShort(usize),
    /// The first byte is not a header's or a data record's sync byte.
    UnknownSync(u8),
    /// A segment does not match its checksum.
    BadChecksum {
        /// Which segment, from 0.
        segment: usize,
        /// The CRC on the tape.
        found: u16,
        /// The CRC of the bytes read.
        expected: u16,
    },
    /// A header was expected here, and a data record was found.
    NotAHeader,
    /// A header is not followed by its data.
    MissingData {
        /// The block's number.
        block: u8,
    },
    /// A header promises more data than its record holds.
    ShortData {
        /// The block's number.
        block: u8,
        /// Bytes the header promises.
        expected: u16,
        /// Bytes in the record.
        found: usize,
    },
    /// A block is not the next one of its file.
    WrongBlock {
        /// The block's number.
        found: u8,
        /// The number that should come next.
        expected: u8,
    },
    /// The tape ends before the file's last block.
    Unfinished,
    /// The name is over 16 bytes, or holds a zero, which ends a name.
    BadName(Vec<u8>),
    /// The file is empty.
    Empty,
    /// The file runs past the end of the CPC's 64 KB address space.
    TooLong(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort(n) => write!(f, "a record needs at least 259 bytes; this has {n}"),
            Self::UnknownSync(b) => write!(f, "sync byte {b:#04x} is not a header or data record"),
            Self::BadChecksum {
                segment,
                found,
                expected,
            } => write!(
                f,
                "segment {segment} has checksum {found:#06x}; its bytes give {expected:#06x}"
            ),
            Self::NotAHeader => write!(f, "found a data record where a header should be"),
            Self::MissingData { block } => write!(f, "block {block} has a header but no data"),
            Self::ShortData {
                block,
                expected,
                found,
            } => write!(
                f,
                "block {block} should hold {expected} bytes; found {found}"
            ),
            Self::WrongBlock { found, expected } => {
                write!(f, "found block {found} where block {expected} should be")
            }
            Self::Unfinished => write!(f, "the tape ends before the file's last block"),
            Self::BadName(name) => write!(
                f,
                "name \"{}\" is over {NAME_LENGTH} bytes or holds a zero byte",
                name.escape_ascii()
            ),
            Self::Empty => write!(f, "the file is empty"),
            Self::TooLong(n) => write!(f, "{n} bytes run past the end of 64 KB"),
        }
    }
}

impl core::error::Error for Error {}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
