/// A classic AmigaDOS volume could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A name is empty, longer than 30 characters, or has a character that
    /// ISO-8859-1 cannot hold.
    InvalidName {
        /// What the name identifies.
        what: &'static str,
        /// The supplied length in characters.
        len: usize,
    },
    /// A path is empty, duplicates an entry or routes through a file.
    BadPath {
        /// The offending path.
        path: String,
        /// Why the path could not be used.
        reason: &'static str,
    },
    /// An entry could not fit.
    DiskFull {
        /// Number of blocks needed.
        needed: u32,
        /// Number of free blocks.
        available: u32,
    },
    /// The partition or a block reference violates the single-bitmap layout.
    InvalidVolume {
        /// The broken layout rule.
        what: &'static str,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidName { what, len } => {
                write!(
                    f,
                    "{what}: must be 1 to 30 ISO-8859-1 characters (got {len})"
                )
            }
            Self::BadPath { path, reason } => write!(f, "bad path {path:?}: {reason}"),
            Self::DiskFull { needed, available } => {
                write!(f, "disk full: {needed} blocks needed, {available} free")
            }
            Self::InvalidVolume { what } => write!(f, "invalid AmigaDOS volume: {what}"),
        }
    }
}

impl std::error::Error for Error {}
