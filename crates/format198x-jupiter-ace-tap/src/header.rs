//! The 25-byte header the ROM builds at `$2301` before it saves.

use crate::Block;

/// Length of a header, without its parity byte.
pub const HEADER_LEN: usize = 25;
/// Length of the space-padded name.
pub const NAME_LEN: usize = 10;

/// What a file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// Dictionary words, written by `SAVE` and read by `LOAD`.
    Dictionary,
    /// A block of memory, written by `BSAVE` and read by `BLOAD`.
    Bytes,
}

/// A decoded header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// Zero for a dictionary. The ROM writes `$20` for bytes, and takes any
    /// value but zero to mean them.
    pub kind_byte: u8,
    /// The name, padded with spaces.
    pub name: [u8; NAME_LEN],
    /// Length of the data, without its parity byte.
    pub length: u16,
    /// Where the data was saved from.
    pub address: u16,
    /// The last ten bytes. For a dictionary these are the ROM's pointers into
    /// it: the word at `$3C4C`, then the eight bytes at `$3C31`. For bytes the
    /// ROM leaves spaces here.
    pub system: [u8; 10],
}

impl Header {
    /// A header for a block of memory, as `BSAVE` writes it.
    #[must_use]
    pub const fn bytes(name: [u8; NAME_LEN], address: u16, length: u16) -> Self {
        Self {
            kind_byte: b' ',
            name,
            length,
            address,
            system: [b' '; 10],
        }
    }

    /// Reads a header block. Returns `None` for a block of any other length,
    /// which is all that marks a header in a TAP. It doesn't check the parity.
    #[must_use]
    pub fn parse(block: &Block) -> Option<Self> {
        let bytes: &[u8; HEADER_LEN + 1] = block.bytes.as_slice().try_into().ok()?;
        let mut name = [0; NAME_LEN];
        name.copy_from_slice(&bytes[1..11]);
        let mut system = [0; 10];
        system.copy_from_slice(&bytes[15..25]);
        Some(Self {
            kind_byte: bytes[0],
            name,
            length: u16::from_le_bytes([bytes[11], bytes[12]]),
            address: u16::from_le_bytes([bytes[13], bytes[14]]),
            system,
        })
    }

    /// The header as a block, with its parity byte.
    #[must_use]
    pub fn to_block(&self) -> Block {
        let mut bytes = [0; HEADER_LEN];
        bytes[0] = self.kind_byte;
        bytes[1..11].copy_from_slice(&self.name);
        bytes[11..13].copy_from_slice(&self.length.to_le_bytes());
        bytes[13..15].copy_from_slice(&self.address.to_le_bytes());
        bytes[15..].copy_from_slice(&self.system);
        Block::with_parity(&bytes)
    }

    /// What the file holds.
    #[must_use]
    pub const fn kind(&self) -> FileKind {
        if self.kind_byte == 0 {
            FileKind::Dictionary
        } else {
            FileKind::Bytes
        }
    }

    /// The name without its trailing spaces.
    #[must_use]
    pub fn trimmed_name(&self) -> &[u8] {
        self.name.trim_ascii_end()
    }
}
