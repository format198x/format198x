/// Why a tune could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The file doesn't start as a YM tune does.
    NotYm,
    /// A related format this crate doesn't read, by its four-letter name:
    /// `YM4!`, `MIX1`, `YMT1` or `YMT2`.
    Unsupported(&'static str),
    /// The header gives a chip clock or frame rate of zero.
    BadHeader,
    /// The file ends before the tune does.
    Truncated,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotYm => f.write_str("not a YM tune"),
            Self::Unsupported(kind) => write!(f, "{kind} files are not supported"),
            Self::BadHeader => f.write_str("the YM tune's header gives no clock or no frame rate"),
            Self::Truncated => f.write_str("the YM tune is cut short"),
        }
    }
}

impl core::error::Error for Error {}
