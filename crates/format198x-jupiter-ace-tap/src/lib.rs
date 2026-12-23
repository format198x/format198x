//! Jupiter Ace `.tap` tape-image codec.
//!
//! A TAP is a run of blocks, each preceded by its length as a little-endian
//! word that doesn't count itself. A file on tape is a header block and a data
//! block. Each ends in a parity byte, the exclusive-or of the bytes before it.
//!
//! The Ace sends a flag byte ahead of each block, `$00` for a header and `$FF`
//! for data. TAP leaves it out, and the parity doesn't cover it, which is what
//! separates this format from the ZX Spectrum's TAP.
//!
//! The flag, the parity and the header are read from the Ace's ROM (Jupiter
//! Cantab, 1982): the save routine at `$1820` and the load routine at `$18A7`.
//! The length word is from "Jupiter Ace — Tape i/o and .TAP file format"
//! (community notes, 2005).

mod error;
mod header;

pub use error::{DecodeError, EncodeError};
pub use header::{FileKind, HEADER_LEN, Header, NAME_LEN};

/// One block, exactly as the TAP stores it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    /// The block's bytes, parity byte included and flag byte left out.
    pub bytes: Vec<u8>,
}

impl Block {
    /// A block holding `payload`, with the parity byte the ROM would add.
    #[must_use]
    pub fn with_parity(payload: &[u8]) -> Self {
        let mut bytes = payload.to_vec();
        bytes.push(parity(payload));
        Self { bytes }
    }

    /// The bytes before the parity byte.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        self.bytes.split_last().map_or(&[], |(_, payload)| payload)
    }

    /// Whether the parity byte is right. The ROM refuses a block when it isn't.
    #[must_use]
    pub fn parity_ok(&self) -> bool {
        !self.bytes.is_empty() && parity(&self.bytes) == 0
    }
}

fn parity(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |parity, byte| parity ^ byte)
}

/// Splits a TAP into its blocks.
///
/// Blocks are kept as they are, whatever their length or parity, so
/// `encode(&decode(bytes)?)? == bytes` for every input this accepts.
///
/// # Errors
///
/// Returns a [`DecodeError`] when the image ends inside a length word or a
/// block.
pub fn decode(bytes: &[u8]) -> Result<Vec<Block>, DecodeError> {
    let mut blocks = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let Some(&[low, high]) = bytes.get(at..at + 2) else {
            return Err(DecodeError::TruncatedLength { at });
        };
        let expected = usize::from(u16::from_le_bytes([low, high]));
        let rest = &bytes[at + 2..];
        let Some(block) = rest.get(..expected) else {
            return Err(DecodeError::TruncatedBlock {
                at,
                expected,
                available: rest.len(),
            });
        };
        blocks.push(Block {
            bytes: block.to_vec(),
        });
        at += 2 + expected;
    }
    Ok(blocks)
}

/// Writes blocks as a TAP.
///
/// # Errors
///
/// Returns [`EncodeError::BlockTooLong`] when a block doesn't fit its 16-bit
/// length word.
pub fn encode(blocks: &[Block]) -> Result<Vec<u8>, EncodeError> {
    let mut out = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let length = u16::try_from(block.bytes.len()).map_err(|_| EncodeError::BlockTooLong {
            index,
            length: block.bytes.len(),
        })?;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&block.bytes);
    }
    Ok(out)
}
