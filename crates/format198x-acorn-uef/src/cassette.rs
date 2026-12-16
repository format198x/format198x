//! Files on a BBC Micro or Acorn Electron cassette, as MOS's cassette filing
//! system reads and writes them.
//!
//! A file is a run of blocks of up to 256 bytes. Each block is a tone, `*`, a
//! header (the file's name, its load and execution addresses, the block's
//! number, length and flags), and the data, with a checksum after each part.
//! The layout is in *The Advanced User Guide for the BBC Microcomputer*
//! (Bray, Dickens and Holmes, 1983), under the cassette filing system, and in
//! Acorn's *BBC Microcomputer System User Guide* (1982), chapter 35. The
//! Acorn Atom's blocks are different and are not read or written here.

use crate::{Chunk, TapeChunk, UefError};

/// The byte each block starts with.
const SYNC: u8 = b'*';
/// The most data MOS puts in one block.
const BLOCK_DATA: usize = 256;
/// The longest name the filing system takes.
const LONGEST_NAME: usize = 10;
/// Block flag bits.
const LOCKED: u8 = 0x01;
const EMPTY: u8 = 0x40;
const LAST: u8 = 0x80;
/// A header's length after the name: its terminator, two addresses, the
/// block's number and length, the flags and four spare bytes.
const HEADER_AFTER_NAME: usize = 1 + 4 + 4 + 2 + 2 + 1 + 4;

/// Cycles of 2400 Hz tone before the first block: the five seconds both
/// books give.
const LEADER: u16 = 12_000;
/// Cycles before each later block: the gap MOS 1.20's own SAVE leaves.
const BETWEEN_BLOCKS: u16 = 2_152;

/// One file on a BBC Micro or Electron cassette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CassetteFile {
    /// One to ten printable ASCII characters.
    pub name: String,
    /// Where `*LOAD` puts the file.
    pub load_address: u32,
    /// Where `*RUN` starts it.
    pub execution_address: u32,
    /// Whether the file can only be started with `*RUN`.
    pub locked: bool,
    /// The file's contents.
    pub data: Vec<u8>,
}

/// Why a cassette file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CassetteError {
    /// The name is empty, over ten characters, or not printable ASCII.
    BadName(String),
    /// The file needs more than the 65,536 blocks a number can count.
    TooLong(usize),
    /// A tape chunk is malformed.
    Chunk(UefError),
    /// A block's data is cut short or does not match its checksum.
    BadData {
        /// The file's name.
        name: String,
        /// The block's number.
        block: u16,
    },
    /// A block is missing: the tape has `found` where `expected` should be.
    MissingBlock {
        /// The file's name.
        name: String,
        /// The block number wanted.
        expected: u16,
        /// The block number found, or `None` at the end of the tape.
        found: Option<u16>,
    },
}

impl core::fmt::Display for CassetteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BadName(name) => write!(
                f,
                "cassette file name {name:?} is not 1 to {LONGEST_NAME} printable ASCII characters"
            ),
            Self::TooLong(bytes) => write!(f, "{bytes} bytes is too long for a cassette file"),
            Self::Chunk(e) => write!(f, "{e}"),
            Self::BadData { name, block } => {
                write!(f, "block {block} of {name:?} is damaged")
            }
            Self::MissingBlock {
                name,
                expected,
                found: Some(found),
            } => write!(
                f,
                "{name:?} has block {found} where block {expected} belongs"
            ),
            Self::MissingBlock {
                name,
                expected,
                found: None,
            } => write!(f, "{name:?} stops before block {expected}"),
        }
    }
}

impl std::error::Error for CassetteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Chunk(e) => Some(e),
            _ => None,
        }
    }
}

/// The filing system's checksum: CRC-16 with polynomial `&1021` from zero.
fn checksum(bytes: &[u8]) -> [u8; 2] {
    let mut crc = 0u16;
    for byte in bytes {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            crc = (crc << 1) ^ if crc & 0x8000 == 0 { 0 } else { 0x1021 };
        }
    }
    crc.to_be_bytes()
}

impl CassetteFile {
    /// The tape chunks that hold this file: a leader tone, its blocks with a
    /// tone before each, and a closing tone.
    ///
    /// # Errors
    ///
    /// Returns [`CassetteError::BadName`] or [`CassetteError::TooLong`] when
    /// the file does not fit the format.
    pub fn to_chunks(&self) -> Result<Vec<Chunk>, CassetteError> {
        if !is_name(self.name.as_bytes()) {
            return Err(CassetteError::BadName(self.name.clone()));
        }
        // An empty file is still one block, with no data.
        let blocks: Vec<&[u8]> = if self.data.is_empty() {
            vec![&[]]
        } else {
            self.data.chunks(BLOCK_DATA).collect()
        };
        let last =
            u16::try_from(blocks.len() - 1).map_err(|_| CassetteError::TooLong(self.data.len()))?;
        let mut chunks = Vec::with_capacity(2 * blocks.len() + 1);
        for (number, data) in (0..=last).zip(blocks) {
            chunks.push(Chunk::carrier(if number == 0 {
                LEADER
            } else {
                BETWEEN_BLOCKS
            }));
            let mut header = self.name.clone().into_bytes();
            header.push(0);
            header.extend_from_slice(&self.load_address.to_le_bytes());
            header.extend_from_slice(&self.execution_address.to_le_bytes());
            header.extend_from_slice(&number.to_le_bytes());
            // At most BLOCK_DATA, so this cannot truncate.
            header.extend_from_slice(&(data.len() as u16).to_le_bytes());
            header.push(
                if self.locked { LOCKED } else { 0 }
                    | if data.is_empty() { EMPTY } else { 0 }
                    | if number == last { LAST } else { 0 },
            );
            header.extend_from_slice(&[0; 4]);
            let mut block = vec![SYNC];
            block.extend_from_slice(&header);
            block.extend_from_slice(&checksum(&header));
            if !data.is_empty() {
                block.extend_from_slice(data);
                block.extend_from_slice(&checksum(data));
            }
            chunks.push(Chunk::implicit_data(&block));
        }
        chunks.push(Chunk::carrier(LEADER));
        Ok(chunks)
    }

    /// Every file in a tape's chunks, in tape order.
    ///
    /// The filing system ignores bytes that do not start a block with a good
    /// header, so this does too: a tape with no such file gives an empty
    /// list.
    ///
    /// # Errors
    ///
    /// Returns an error when a chunk is malformed, a block's data is damaged,
    /// or a file's blocks are not all there in order.
    pub fn read_all(chunks: &[Chunk]) -> Result<Vec<Self>, CassetteError> {
        let mut bytes = Vec::new();
        for chunk in chunks {
            match chunk.tape().map_err(CassetteError::Chunk)? {
                Some(TapeChunk::ImplicitData(data)) => bytes.extend_from_slice(data),
                Some(TapeChunk::DefinedFormat {
                    data_bits: 8, data, ..
                }) => bytes.extend_from_slice(data),
                _ => {}
            }
        }

        let mut files = Vec::new();
        let mut open: Option<(Self, u16)> = None;
        let mut rest = bytes.as_slice();
        while let Some(at) = rest.iter().position(|b| *b == SYNC) {
            rest = &rest[at + 1..];
            let Some((block, after)) = Block::parse(rest) else {
                continue;
            };
            rest = after;
            let name = String::from_utf8_lossy(block.name).into_owned();
            let (mut file, expected) = match open.take() {
                Some((file, expected)) if file.name == name => (file, expected),
                Some((file, expected)) => {
                    return Err(CassetteError::MissingBlock {
                        name: file.name,
                        expected,
                        found: None,
                    });
                }
                None => (
                    Self {
                        name,
                        load_address: block.load_address,
                        execution_address: block.execution_address,
                        locked: block.flags & LOCKED != 0,
                        data: Vec::new(),
                    },
                    0,
                ),
            };
            if block.number != expected {
                return Err(CassetteError::MissingBlock {
                    name: file.name,
                    expected,
                    found: Some(block.number),
                });
            }
            if block.length > 0 {
                let Some((data, after)) = split_checked(rest, block.length) else {
                    return Err(CassetteError::BadData {
                        name: file.name,
                        block: block.number,
                    });
                };
                file.data.extend_from_slice(data);
                rest = after;
            }
            if block.flags & LAST != 0 {
                files.push(file);
            } else {
                // No machine can load a file this long: wrap, don't panic.
                open = Some((file, expected.wrapping_add(1)));
            }
        }
        match open {
            Some((file, expected)) => Err(CassetteError::MissingBlock {
                name: file.name,
                expected,
                found: None,
            }),
            None => Ok(files),
        }
    }
}

fn is_name(name: &[u8]) -> bool {
    (1..=LONGEST_NAME).contains(&name.len()) && name.iter().all(|b| matches!(b, b' '..=b'~'))
}

/// `length` bytes whose checksum follows them, and what comes after.
fn split_checked(bytes: &[u8], length: usize) -> Option<(&[u8], &[u8])> {
    let (body, rest) = bytes.split_at_checked(length)?;
    let (sum, rest) = rest.split_first_chunk::<2>()?;
    (*sum == checksum(body)).then_some((body, rest))
}

/// A block's header.
struct Block<'a> {
    name: &'a [u8],
    load_address: u32,
    execution_address: u32,
    number: u16,
    length: usize,
    flags: u8,
}

impl<'a> Block<'a> {
    /// The header at the start of `bytes`, just after the `*`, and what
    /// follows it. `None` when there is no header with a good checksum.
    fn parse(bytes: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let name_length = bytes.iter().take(LONGEST_NAME + 1).position(|b| *b == 0)?;
        let (header, rest) = split_checked(bytes, name_length + HEADER_AFTER_NAME)?;
        let (name, fields) = header.split_at(name_length);
        if !is_name(name) {
            return None;
        }
        let [_, l0, l1, l2, l3, e0, e1, e2, e3, n0, n1, s0, s1, flags, ..] = *fields else {
            return None;
        };
        Some((
            Self {
                name,
                load_address: u32::from_le_bytes([l0, l1, l2, l3]),
                execution_address: u32::from_le_bytes([e0, e1, e2, e3]),
                number: u16::from_le_bytes([n0, n1]),
                length: usize::from(u16::from_le_bytes([s0, s1])),
                flags,
            },
            rest,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(length: usize) -> CassetteFile {
        CassetteFile {
            name: "FAIRWAY".to_owned(),
            load_address: 0xFFFF_0E00,
            execution_address: 0xFFFF_8023,
            locked: false,
            data: (0..length).map(|i| (i * 7) as u8).collect(),
        }
    }

    #[test]
    fn files_read_back_as_written() {
        for length in [0, 1, 255, 256, 257, 512, 5000] {
            for locked in [false, true] {
                let want = CassetteFile {
                    locked,
                    ..file(length)
                };
                let chunks = want.to_chunks().expect("writes");
                assert_eq!(chunks.len(), 2 * length.div_ceil(256).max(1) + 1);
                assert_eq!(CassetteFile::read_all(&chunks), Ok(vec![want]));
            }
        }
    }

    #[test]
    fn several_files_share_a_tape() {
        let (a, mut b) = (file(300), file(2));
        b.name = "B".to_owned();
        let mut chunks = a.to_chunks().expect("writes");
        chunks.extend(b.to_chunks().expect("writes"));
        assert_eq!(CassetteFile::read_all(&chunks), Ok(vec![a, b]));
    }

    #[test]
    fn names_and_sizes_that_do_not_fit_are_refused() {
        for name in ["", "ELEVENCHARS", "caf\u{e9}", "A\0B"] {
            let mut bad = file(1);
            bad.name = name.to_owned();
            assert_eq!(
                bad.to_chunks(),
                Err(CassetteError::BadName(name.to_owned()))
            );
        }
        let long = 65_536 * 256 + 1;
        assert_eq!(file(long).to_chunks(), Err(CassetteError::TooLong(long)));
    }

    #[test]
    fn damage_is_reported_and_noise_is_not() {
        let good = file(600).to_chunks().expect("writes");
        // Blocks are the odd chunks; the data starts after a 28-byte header.
        let mut damaged = good.clone();
        damaged[3].data[40] ^= 1;
        assert_eq!(
            CassetteFile::read_all(&damaged),
            Err(CassetteError::BadData {
                name: "FAIRWAY".to_owned(),
                block: 1
            })
        );
        let mut missing = good.clone();
        missing.remove(3);
        assert_eq!(
            CassetteFile::read_all(&missing),
            Err(CassetteError::MissingBlock {
                name: "FAIRWAY".to_owned(),
                expected: 1,
                found: Some(2)
            })
        );
        assert_eq!(
            CassetteFile::read_all(&good[..2]),
            Err(CassetteError::MissingBlock {
                name: "FAIRWAY".to_owned(),
                expected: 1,
                found: None
            })
        );
        let noise = [Chunk::implicit_data(b"*\xAA**not a header")];
        assert_eq!(CassetteFile::read_all(&noise), Ok(vec![]));
        assert_eq!(
            CassetteFile::read_all(&[Chunk::new(0x0110, vec![1])]),
            Err(CassetteError::Chunk(UefError::MalformedChunk {
                id: 0x0110,
                needed: 2
            }))
        );
    }
}
