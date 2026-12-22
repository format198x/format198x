use crate::layout::{BSIZE, OFS_DATA};

/// Which Amiga filesystem to write.
///
/// The two differ only in their data blocks: [`Ofs`](Self::Ofs) wraps each in a
/// 24-byte header (type/key/sequence/size/next/checksum), so a block holds 488
/// payload bytes and the file is a self-describing chain; [`Ffs`](Self::Ffs)
/// stores raw 512-byte sectors and relies entirely on the header/extension
/// pointer tables. The root, bitmap, directory, and file-header blocks are
/// identical between them.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum FileSystem {
    /// Old File System (`DOS\0`) — headered data blocks.
    #[default]
    Ofs,
    /// Fast File System (`DOS\1`) — raw data sectors.
    Ffs,
}

impl FileSystem {
    /// The boot-block DOS-type byte (offset 3): 0 for OFS, 1 for FFS.
    pub(crate) fn dos_type(self) -> u8 {
        match self {
            Self::Ofs => 0,
            Self::Ffs => 1,
        }
    }

    /// Payload bytes per data block: OFS reserves 24 for the block header.
    pub(crate) fn data_capacity(self) -> usize {
        match self {
            Self::Ofs => OFS_DATA,
            Self::Ffs => BSIZE,
        }
    }
}
