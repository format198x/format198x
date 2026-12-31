/// Why an ADF operation failed.
///
/// The write path validates its inputs and the read path validates the image,
/// rather than panicking. Marked `#[non_exhaustive]` so later filesystem
/// variants can add error kinds without a breaking change.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The image is a valid Amiga floppy but has no AmigaDOS filesystem.
    /// Bootblock and other non-DOS disks are not damaged; they simply cannot
    /// be interpreted through [`Disk`](crate::Disk).
    NotAFilesystem,
    /// A file or volume name is empty, longer than 30 characters, or has a
    /// character that ISO-8859-1 cannot hold, such as `€`. An accent must be
    /// part of its letter: `é` spelt as `e` and a combining accent is two
    /// characters, and the second is refused.
    InvalidName {
        /// Which name was rejected — e.g. `"file name"`, `"volume name"`.
        what: &'static str,
        /// The length supplied, in characters.
        len: usize,
    },
    /// The content does not fit on the volume's media. Counts are in 512-byte
    /// blocks.
    DiskFull {
        /// Blocks the content requires.
        needed: u32,
        /// Blocks the disk leaves free for the file tree.
        available: u32,
    },
    /// A path could not be used — on the write side it is empty, already
    /// exists, or routes a directory through a file; on the read side it names
    /// the wrong kind (a file where a directory was expected, or vice versa).
    BadPath {
        /// The offending path.
        path: String,
        /// Why it was rejected.
        reason: &'static str,
    },
    /// The image is not a valid ADF — wrong size, a block
    /// pointer out of range, a structural loop, or a bad checksum ([`Disk`](crate::Disk)).
    Corrupt {
        /// What was malformed.
        what: &'static str,
    },
    /// A path was not found in the volume ([`Disk::read`](crate::Disk::read), [`Disk::list`](crate::Disk::list)).
    NotFound {
        /// The path that did not resolve.
        path: String,
    },
    /// A CHS or block address lies outside the image's geometry
    /// ([`Image`](crate::Image), [`ImageMut`](crate::ImageMut)).
    ///
    /// The raw layer returns this rather than indexing and panicking, because
    /// this crate is destined for an FFI boundary where unwinding is undefined
    /// behaviour.
    OutOfBounds {
        /// Which coordinate was out of range — `"cylinder"`, `"head"`,
        /// `"sector"` or `"block"`.
        what: &'static str,
        /// The value asked for.
        got: u32,
        /// One past the last valid value.
        limit: u32,
    },
    /// A sector write supplied something other than a whole 512-byte sector
    /// ([`ImageMut::write_sector`](crate::ImageMut::write_sector)).
    BadSectorLength {
        /// The length supplied.
        got: usize,
    },
    /// The image is a disk image in a container this crate does not read
    /// ([`Disk::open`](crate::Disk::open)). Named rather than measured: an IPF
    /// or a `.adz` told its *size* is wrong sends the reader hunting a
    /// truncated ADF that never existed.
    UnsupportedContainer {
        /// Short name of the format the leading bytes identify — e.g.
        /// `"IPF"`, `"gzip"`.
        format: &'static str,
        /// What it is, in a clause that finishes "…, which this crate does
        /// not read".
        detail: &'static str,
    },
    /// The boot block names an AmigaDOS filesystem this crate does not read,
    /// such as `DOS\4`/`DOS\5` (directory cache) or `DOS\6`/`DOS\7` (long
    /// names) ([`Disk::open`](crate::Disk::open)). The disk is not damaged.
    UnsupportedFilesystem {
        /// The type byte after `DOS`.
        dos_type: u8,
    },
    /// An extended ADF is malformed ([`ExtendedAdf`](crate::ExtendedAdf)).
    CorruptExtendedAdf {
        /// The track at fault, or `None` for the header. Tracks count from 0,
        /// cylinder × 2 + head.
        track: Option<u16>,
        /// What was malformed.
        what: &'static str,
    },
    /// An extended ADF is sound as far as it was read, but it uses something
    /// this crate does not read ([`ExtendedAdf`](crate::ExtendedAdf)).
    UnsupportedExtendedAdf {
        /// The track at fault, or `None` for the whole image. Tracks count from
        /// 0, cylinder × 2 + head.
        track: Option<u16>,
        /// What is not supported.
        what: &'static str,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAFilesystem => write!(f, "ADF has no AmigaDOS filesystem"),
            Self::InvalidName { what, len } => {
                write!(
                    f,
                    "{what}: must be 1 to 30 ISO-8859-1 characters (got {len})"
                )
            }
            Self::DiskFull { needed, available } => {
                write!(f, "disk full: {needed} blocks needed, {available} free")
            }
            Self::BadPath { path, reason } => write!(f, "bad path {path:?}: {reason}"),
            Self::Corrupt { what } => write!(f, "corrupt ADF: {what}"),
            Self::NotFound { path } => write!(f, "not found: {path:?}"),
            Self::OutOfBounds { what, got, limit } => {
                write!(f, "{what} {got} is out of range (0..{limit})")
            }
            Self::BadSectorLength { got } => {
                write!(f, "a sector is 512 bytes (got {got})")
            }
            Self::UnsupportedContainer { format, detail } => write!(
                f,
                "not an ADF: the file is {format} — {detail}, which this crate does not read"
            ),
            Self::CorruptExtendedAdf { track, what } => match track {
                Some(track) => write!(f, "corrupt extended ADF: track {track}: {what}"),
                None => write!(f, "corrupt extended ADF: {what}"),
            },
            Self::UnsupportedExtendedAdf { track, what } => match track {
                Some(track) => write!(f, "unsupported extended ADF: track {track}: {what}"),
                None => write!(f, "unsupported extended ADF: {what}"),
            },
            Self::UnsupportedFilesystem { dos_type } => {
                let kind = match dos_type {
                    4 | 5 => " (directory cache)",
                    6 | 7 => " (long names)",
                    _ => "",
                };
                write!(
                    f,
                    "AmigaDOS filesystem DOS\\{dos_type}{kind}, which this crate does not read"
                )
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<format198x_commodore_amiga_dos::Error> for Error {
    fn from(error: format198x_commodore_amiga_dos::Error) -> Self {
        use format198x_commodore_amiga_dos::Error as Shared;
        match error {
            Shared::InvalidName { what, len } => Self::InvalidName { what, len },
            Shared::BadPath { path, reason } => Self::BadPath { path, reason },
            Shared::DiskFull { needed, available } => Self::DiskFull { needed, available },
            Shared::InvalidVolume { what } => Self::Corrupt { what },
        }
    }
}
