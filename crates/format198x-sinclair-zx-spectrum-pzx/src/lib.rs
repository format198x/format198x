//! Perfect ZX Tape v1 block layout.
//!
//! See [Patrik Rak's specification](https://github.com/kounch/pzxtools/blob/main/docs/pzx_format.txt).
//! Timing is in 3.5 MHz reference T-states. The codec never expands repetitions
//! or bits into a pulse buffer. Machine policy belongs in the player.

use std::fmt;

const HEADER: [u8; 4] = *b"PZXT";
const HIGH: u32 = 1 << 31;
const EXTENDED: u16 = 1 << 15;

/// A validated block, including the original payload for lossless encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block<'a> {
    tag: [u8; 4],
    payload: &'a [u8],
    kind: Kind<'a>,
}

impl<'a> Block<'a> {
    /// Construct a block from bytes, validating all fields needed by its view.
    ///
    /// # Errors
    ///
    /// Returns an error for a malformed recognised payload or an unsupported
    /// major version. Unrecognised block types are preserved opaquely.
    pub fn new(tag: [u8; 4], payload: &'a [u8]) -> Result<Self, Error> {
        let kind = match &tag {
            b"PZXT" => {
                let Some((&major, rest)) = payload.split_first() else {
                    return Err(Error::Malformed(tag));
                };
                let Some((&minor, metadata)) = rest.split_first() else {
                    return Err(Error::Malformed(tag));
                };
                if major != 1 {
                    return Err(Error::UnsupportedMajor(major));
                }
                Kind::Header { minor, metadata }
            }
            b"PULS" => {
                let mut remaining = payload;
                while !remaining.is_empty() {
                    read_pulse(&mut remaining).ok_or(Error::Malformed(tag))?;
                }
                Kind::Pulses(Pulses(payload))
            }
            b"DATA" => Kind::Data(Data::parse(payload).ok_or(Error::Malformed(tag))?),
            b"PAUS" => {
                let timing = read_u32(&mut &payload[..]).ok_or(Error::Malformed(tag))?;
                Kind::Pause {
                    high: timing & HIGH != 0,
                    duration: timing & !HIGH,
                }
            }
            b"BRWS" => Kind::Browse(payload),
            b"STOP" => {
                let flags = read_u16(&mut &payload[..]).ok_or(Error::Malformed(tag))?;
                Kind::Stop {
                    only_48k: flags == 1,
                }
            }
            _ => Kind::Unknown,
        };
        Ok(Self { tag, payload, kind })
    }

    #[must_use]
    pub const fn tag(self) -> [u8; 4] {
        self.tag
    }

    #[must_use]
    pub const fn payload(self) -> &'a [u8] {
        self.payload
    }

    #[must_use]
    pub const fn kind(self) -> Kind<'a> {
        self.kind
    }
}

/// Content available to a player. The original payload retains unused bits,
/// trailing bytes, and metadata even when the player ignores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind<'a> {
    Header { minor: u8, metadata: &'a [u8] },
    Pulses(Pulses<'a>),
    Data(Data<'a>),
    Pause { high: bool, duration: u32 },
    Browse(&'a [u8]),
    Stop { only_48k: bool },
    Unknown,
}

/// A PULS block starts low. Each pulse, including a zero-length pulse, flips
/// the level. An even repeat count of zero-length pulses has no net effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pulses<'a>(&'a [u8]);

impl Pulses<'_> {
    pub fn runs(&self) -> impl Iterator<Item = PulseRun> + '_ {
        let mut remaining = self.0;
        std::iter::from_fn(move || read_pulse(&mut remaining))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulseRun {
    pub count: u16,
    pub duration: u32,
}

fn read_pulse(bytes: &mut &[u8]) -> Option<PulseRun> {
    let first = read_u16(bytes)?;
    let (count, duration) = if first > EXTENDED {
        (first & !EXTENDED, read_u16(bytes)?)
    } else {
        (1, first)
    };
    let duration = if duration & EXTENDED == 0 {
        u32::from(duration)
    } else {
        (u32::from(duration & !EXTENDED) << 16) | u32::from(read_u16(bytes)?)
    };
    Some(PulseRun { count, duration })
}

/// A DATA block, with symbols stored as sequences of little-endian durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Data<'a> {
    pub high: bool,
    pub tail: u16,
    pub bit_count: u32,
    symbols: [&'a [u8]; 2],
    bytes: &'a [u8],
}

impl<'a> Data<'a> {
    fn parse(mut bytes: &'a [u8]) -> Option<Self> {
        let count = read_u32(&mut bytes)?;
        let tail = read_u16(&mut bytes)?;
        let [p0, p1] = take::<2>(&mut bytes)?;
        let (zeros, remaining) = bytes.split_at_checked(usize::from(p0) * 2)?;
        let (ones, remaining) = remaining.split_at_checked(usize::from(p1) * 2)?;
        let bit_count = count & !HIGH;
        let data_len = usize::try_from(bit_count.div_ceil(8)).ok()?;
        Some(Self {
            high: count & HIGH != 0,
            tail,
            bit_count,
            symbols: [zeros, ones],
            bytes: remaining.get(..data_len)?,
        })
    }

    /// Packed bits. Only the high bits through `bit_count` are played.
    #[must_use]
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }

    pub fn symbol(self, bit: bool) -> impl ExactSizeIterator<Item = u16> + 'a {
        self.symbols[usize::from(bit)]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
    }

    pub fn bits(self) -> impl Iterator<Item = bool> + 'a {
        self.bytes
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |shift| (byte >> shift) & 1 != 0))
            .take(self.bit_count as usize)
    }
}

/// An invalid file or block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    MissingHeader,
    Truncated { offset: usize },
    UnsupportedMajor(u8),
    Malformed([u8; 4]),
    BlockTooLarge([u8; 4]),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader => f.write_str("missing initial PZXT block"),
            Self::Truncated { offset } => write!(f, "truncated PZX block at byte {offset}"),
            Self::UnsupportedMajor(major) => write!(f, "unsupported PZX major version {major}"),
            Self::Malformed(tag) => {
                write!(f, "malformed PZX {} block", String::from_utf8_lossy(tag))
            }
            Self::BlockTooLarge(tag) => write!(
                f,
                "PZX {} block exceeds the size field",
                String::from_utf8_lossy(tag)
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Decode a complete v1 file. A later header also has its version checked.
///
/// # Errors
///
/// Returns an error for a missing header, truncated block, malformed
/// recognised payload, or unsupported major version.
pub fn decode(bytes: &[u8]) -> Result<Vec<Block<'_>>, Error> {
    if !bytes.starts_with(&HEADER) {
        return Err(Error::MissingHeader);
    }
    let mut remaining = bytes;
    let mut blocks = Vec::new();
    while !remaining.is_empty() {
        let offset = bytes.len() - remaining.len();
        let truncated = Error::Truncated { offset };
        let tag = take::<4>(&mut remaining).ok_or(truncated)?;
        let length = read_u32(&mut remaining).ok_or(truncated)?;
        let length = usize::try_from(length).map_err(|_| Error::BlockTooLarge(tag))?;
        let (payload, rest) = remaining.split_at_checked(length).ok_or(truncated)?;
        blocks.push(Block::new(tag, payload)?);
        remaining = rest;
    }
    Ok(blocks)
}

/// Encode validated blocks without altering unknown types or padding.
///
/// # Errors
///
/// Returns an error when the first block is not PZXT or a payload cannot be
/// represented in a 32-bit size field.
pub fn encode(blocks: &[Block<'_>]) -> Result<Vec<u8>, Error> {
    if blocks.first().map(|block| block.tag) != Some(HEADER) {
        return Err(Error::MissingHeader);
    }
    let mut bytes = Vec::new();
    for block in blocks {
        let length =
            u32::try_from(block.payload.len()).map_err(|_| Error::BlockTooLarge(block.tag))?;
        bytes.extend_from_slice(&block.tag);
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(block.payload);
    }
    Ok(bytes)
}

fn take<const N: usize>(remaining: &mut &[u8]) -> Option<[u8; N]> {
    let (head, tail) = remaining.split_at_checked(N)?;
    *remaining = tail;
    head.try_into().ok()
}

fn read_u16(remaining: &mut &[u8]) -> Option<u16> {
    Some(u16::from_le_bytes(take(remaining)?))
}

fn read_u32(remaining: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(take(remaining)?))
}
