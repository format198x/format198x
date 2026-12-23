//! Typed failures for Jupiter Ace TAP decoding and encoding.

/// Why a byte stream isn't a Jupiter Ace TAP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecodeError {
    /// One byte was left where a block's length word should be.
    TruncatedLength {
        /// Offset of the length word.
        at: usize,
    },
    /// The image ended before the end of a block.
    TruncatedBlock {
        /// Offset of the block's length word.
        at: usize,
        /// The length it gives.
        expected: usize,
        /// The bytes that were left.
        available: usize,
    },
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TruncatedLength { at } => {
                write!(
                    f,
                    "Jupiter Ace TAP ends inside the block length at byte {at}"
                )
            }
            Self::TruncatedBlock {
                at,
                expected,
                available,
            } => write!(
                f,
                "Jupiter Ace TAP block at byte {at} should be {expected} bytes, but {available} are left"
            ),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Why blocks can't be written as a Jupiter Ace TAP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodeError {
    /// The block is longer than a 16-bit length can say.
    BlockTooLong {
        /// Position of the block in the list.
        index: usize,
        /// Its length, parity byte included.
        length: usize,
    },
}

impl core::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BlockTooLong { index, length } => write!(
                f,
                "Jupiter Ace TAP block {index} is {length} bytes; the most is 65535"
            ),
        }
    }
}

impl std::error::Error for EncodeError {}
