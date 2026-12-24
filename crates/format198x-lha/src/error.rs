use crate::Method;

/// Why an archive, or one file in it, could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The data does not start with an LHA header.
    NotLha,
    /// The archive ends part-way through a header or a file's packed data.
    Truncated,
    /// A header's own sizes do not fit together.
    BadHeader,
    /// A header's checksum or CRC does not match its contents.
    BadHeaderChecksum,
    /// A header level this crate does not read. It reads 0, 1 and 2.
    UnsupportedLevel(u8),
    /// A packing method this crate does not unpack.
    UnsupportedMethod(Method),
    /// The unpacked file would be larger than the limit the caller gave.
    TooLarge {
        /// The size the header states.
        size: u64,
    },
    /// The packed data is not valid for its method.
    BadData,
    /// The file unpacked, but its CRC is not the one the header states.
    BadCrc {
        /// The CRC in the header.
        stated: u16,
        /// The CRC of the unpacked bytes.
        found: u16,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotLha => write!(f, "not an LHA archive"),
            Self::Truncated => write!(f, "the LHA archive is cut short"),
            Self::BadHeader => write!(f, "an LHA header's sizes do not fit together"),
            Self::BadHeaderChecksum => write!(f, "an LHA header fails its checksum"),
            Self::UnsupportedLevel(level) => {
                write!(f, "LHA header level {level} is not supported")
            }
            Self::UnsupportedMethod(method) => {
                write!(f, "LHA packing method {method} is not supported")
            }
            Self::TooLarge { size } => {
                write!(f, "the file unpacks to {size} bytes, more than the limit")
            }
            Self::BadData => write!(f, "the packed data is damaged"),
            Self::BadCrc { stated, found } => write!(
                f,
                "the unpacked file is damaged: its CRC is {found:04X}, not {stated:04X}"
            ),
        }
    }
}

impl core::error::Error for Error {}
