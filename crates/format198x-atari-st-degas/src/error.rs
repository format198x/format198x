/// Why a DEGAS picture could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The first word names no ST screen mode.
    NotDegas,
    /// The file ends before the picture does.
    Truncated,
    /// A compressed line runs past its end.
    BadRun,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NotDegas => "not a DEGAS picture",
            Self::Truncated => "the DEGAS picture is cut short",
            Self::BadRun => "the DEGAS picture's compressed data is damaged",
        })
    }
}

impl core::error::Error for Error {}
