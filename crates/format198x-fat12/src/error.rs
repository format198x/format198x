use std::fmt;

/// Why a disk couldn't be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The image stops before the end of its directory.
    TooShort,
    /// The image or layout isn't a FAT12 disk with 512-byte sectors.
    NotFat12,
    /// The data of a file or folder is missing, or its place on the disk makes no sense.
    DamagedFile(String),
    /// A name the directory can't hold.
    BadName(String),
    /// Two files or folders in one place have this name.
    DuplicateName(String),
    /// A file is marked as a folder or a disk label.
    NotAFile(String),
    /// This folder is inside too many others: see [`DEEPEST`](crate::DEEPEST).
    TooDeep(String),
    /// More files than the root directory holds.
    TooManyFiles {
        /// Files and labels to write.
        files: usize,
        /// The most the directory holds.
        limit: usize,
    },
    /// This file didn't fit.
    Full(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "the disk image stops before the end of its directory"),
            Self::NotFat12 => write!(f, "this isn't a FAT12 disk with 512-byte sectors"),
            Self::DamagedFile(name) => write!(f, "{name} is damaged or not all there"),
            Self::BadName(name) => write!(
                f,
                "{name:?} can't be a file name: use up to eight capitals or digits, then up to \
                 three more after a dot"
            ),
            Self::DuplicateName(name) => write!(f, "two files or folders are called {name}"),
            Self::NotAFile(name) => write!(f, "{name} is marked as a folder or disk label"),
            Self::TooDeep(name) => write!(f, "{name} is inside too many other folders"),
            Self::TooManyFiles { files, limit } => {
                write!(f, "{files} files won't fit in a directory of {limit}")
            }
            Self::Full(name) => write!(f, "the disk is full: {name} doesn't fit"),
        }
    }
}

impl std::error::Error for Error {}
