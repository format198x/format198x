/// Why a NEOchrome picture could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The first two words are not a NEOchrome header's.
    NotNeochrome,
    /// The file ends before the picture does.
    Truncated,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NotNeochrome => "not a NEOchrome picture",
            Self::Truncated => "the NEOchrome picture is cut short",
        })
    }
}

impl core::error::Error for Error {}
