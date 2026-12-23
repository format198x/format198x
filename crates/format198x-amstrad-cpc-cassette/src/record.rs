//! Records: a sync byte, checked segments and a trailer.

use crate::Error;

/// Bytes in a segment, each followed by its two-byte CRC.
pub const SEGMENT_LENGTH: usize = 256;

/// The trailer the firmware writes: 32 one bits.
const TRAILER: [u8; 4] = [0xff; 4];
const SEGMENT_ON_TAPE: usize = SEGMENT_LENGTH + 2;

/// Which half of a block a record is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {
    /// Says what the data after it is (sync byte `$2C`).
    Header,
    /// Up to 2 KB of a file (sync byte `$16`).
    Data,
}

impl RecordKind {
    /// The byte that ends the leader.
    #[must_use]
    pub const fn sync(self) -> u8 {
        match self {
            Self::Header => 0x2c,
            Self::Data => 0x16,
        }
    }

    /// The kind a sync byte marks.
    #[must_use]
    pub const fn from_sync(byte: u8) -> Option<Self> {
        match byte {
            0x2c => Some(Self::Header),
            0x16 => Some(Self::Data),
            _ => None,
        }
    }
}

/// One record's contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Header or data.
    pub kind: RecordKind,
    /// The bytes. [`Record::encode`] pads them with zeros to a whole segment,
    /// so a decoded record is always a multiple of 256 bytes long.
    pub data: Vec<u8>,
}

impl Record {
    /// A record of `data`.
    #[must_use]
    pub const fn new(kind: RecordKind, data: Vec<u8>) -> Self {
        Self { kind, data }
    }

    /// The bytes on the tape, from the sync byte to the end of the trailer.
    /// An empty record is written as one segment of zeros, because a record
    /// holds at least one byte (*CPC464 Firmware*, section 8.2).
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let segments = self.data.len().div_ceil(SEGMENT_LENGTH).max(1);
        let mut tape = Vec::with_capacity(1 + segments * SEGMENT_ON_TAPE + TRAILER.len());
        tape.push(self.kind.sync());
        for index in 0..segments {
            let rest = self.data.get(index * SEGMENT_LENGTH..).unwrap_or(&[]);
            let chunk = &rest[..rest.len().min(SEGMENT_LENGTH)];
            let mut segment = [0; SEGMENT_LENGTH];
            segment[..chunk.len()].copy_from_slice(chunk);
            tape.extend(segment);
            tape.extend(checksum(&segment).to_be_bytes());
        }
        tape.extend(TRAILER);
        tape
    }

    /// Read a record from its sync byte on. Whatever follows the last whole
    /// segment is the trailer, and is ignored: tapes differ in how much of it
    /// survives.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TooShort`] without a whole segment,
    /// [`Error::UnknownSync`] for any other kind of record, and
    /// [`Error::BadChecksum`] for damaged data.
    pub fn decode(tape: &[u8]) -> Result<Self, Error> {
        let (&sync, body) = tape.split_first().ok_or(Error::TooShort(0))?;
        let kind = RecordKind::from_sync(sync).ok_or(Error::UnknownSync(sync))?;
        if body.len() < SEGMENT_ON_TAPE {
            return Err(Error::TooShort(tape.len()));
        }
        let mut data = Vec::with_capacity(body.len());
        for (segment, bytes) in body.as_chunks::<SEGMENT_ON_TAPE>().0.iter().enumerate() {
            let (bytes, crc) = bytes.split_at(SEGMENT_LENGTH);
            let found = u16::from_be_bytes([crc[0], crc[1]]);
            let expected = checksum(bytes);
            if found != expected {
                return Err(Error::BadChecksum {
                    segment,
                    found,
                    expected,
                });
            }
            data.extend_from_slice(bytes);
        }
        Ok(Self { kind, data })
    }
}

/// The complement of a CRC-16 with polynomial X^16 + X^12 + X^5 + 1 and a seed
/// of `$FFFF` (*CPC464 Firmware*, section 8.2).
fn checksum(data: &[u8]) -> u16 {
    !data.iter().fold(0xffff, |crc, &byte| {
        (0..8).fold(crc ^ (u16::from(byte) << 8), |crc: u16, _| {
            if crc & 0x8000 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 0x1021
            }
        })
    })
}
