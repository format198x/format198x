//! LHA archives (`.lha`, `.lzh`): list what one holds, and unpack it.
//!
//! LHA was the Amiga's usual archive format, and common in Japan and on the
//! Atari ST. The same bytes mean the same thing on every machine, so this
//! crate never asks which one made an archive.
//!
//! It reads header levels 0, 1 and 2, and unpacks files that are stored
//! (`-lh0-`, `-lz4-`) or packed with `-lh1-`, `-lh4-`, `-lh5-`, `-lh6-` or
//! `-lh7-`.
//! A file packed any other way is still listed. It does not write archives.
//!
//! Damaged or hostile archives give an [`Error`], never a panic.
//!
//! # Sources
//!
//! The header layouts follow Masaru Oki's `header.doc` (2 March 1992), as
//! distributed in translation with LHa for UNIX, which quotes the `lhx.doc`
//! of LHA's author, Haruyasu Yoshizaki. The `-lh5-` family is the scheme of
//! Haruhiko Okumura's `ar` archiver, and `-lh1-` that of the LZHUF program by
//! Okumura and Yoshizaki. The code here was written for this crate.
#![no_std]

extern crate alloc;

mod crc;
mod error;
mod header;
mod lh1;
mod lzh;

use alloc::vec::Vec;

pub use error::Error;

/// Whether `data` looks like an LHA archive.
///
/// This checks the first header's fixed marks and nothing more, so it can be
/// fooled. [`Archive::parse`] checks the archive properly.
#[must_use]
pub fn is_lha(data: &[u8]) -> bool {
    header::looks_like(data)
}

/// How a file is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Method {
    /// `-lh0-` or `-lz4-`: not packed at all.
    Stored,
    /// `-lh1-`: LHarc's method, before LHA. Matches reach back 4 KB.
    Lh1,
    /// `-lh4-`: matches reach back 4 KB.
    Lh4,
    /// `-lh5-`: matches reach back 8 KB. By far the most common.
    Lh5,
    /// `-lh6-`: matches reach back 32 KB.
    Lh6,
    /// `-lh7-`: matches reach back 64 KB.
    Lh7,
    /// `-lhd-`: a folder, with no data.
    Folder,
    /// Any other method, by the five characters that name it.
    Other([u8; 5]),
}

impl Method {
    fn from_id(id: [u8; 5]) -> Self {
        match &id {
            b"-lh0-" | b"-lz4-" => Self::Stored,
            b"-lh1-" => Self::Lh1,
            b"-lh4-" => Self::Lh4,
            b"-lh5-" => Self::Lh5,
            b"-lh6-" => Self::Lh6,
            b"-lh7-" => Self::Lh7,
            b"-lhd-" => Self::Folder,
            _ => Self::Other(id),
        }
    }
}

impl core::fmt::Display for Method {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Stored => f.write_str("-lh0-"),
            Self::Lh1 => f.write_str("-lh1-"),
            Self::Lh4 => f.write_str("-lh4-"),
            Self::Lh5 => f.write_str("-lh5-"),
            Self::Lh6 => f.write_str("-lh6-"),
            Self::Lh7 => f.write_str("-lh7-"),
            Self::Folder => f.write_str("-lhd-"),
            Self::Other(id) => write!(f, "{}", id.escape_ascii()),
        }
    }
}

/// When a file was last changed, as its archive records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modified {
    /// Local time in MS-DOS form, exact to two seconds.
    Dos {
        /// Hours, minutes and half-seconds, from the top bits down.
        time: u16,
        /// Years since 1980, month and day, from the top bits down.
        date: u16,
    },
    /// Seconds since the start of 1970.
    Unix(u32),
}

/// One file or folder in an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Member<'a> {
    /// How it is packed.
    pub method: Method,
    /// The level of its header: 0, 1 or 2.
    pub level: u8,
    /// Its path as the archive gives it, with `/` between folders.
    ///
    /// The bytes are in whatever character set the archive's maker used:
    /// Latin-1 on an Amiga, often Shift JIS in Japan. Don't use this as a
    /// place to write a file. [`safe_path`](Self::safe_path) is for that.
    pub path: Vec<u8>,
    /// Its size once unpacked, as the header states it.
    pub size: u64,
    /// When it was last changed.
    pub modified: Option<Modified>,
    /// The CRC of the unpacked file. The oldest archives have none.
    pub crc: Option<u16>,
    /// A letter for the system the archive was made on, such as `A` for the
    /// Amiga, `M` for MS-DOS or `U` for Unix.
    pub os: Option<u8>,
    /// Its comment, in the same character set as the path.
    pub comment: Option<Vec<u8>>,
    /// Its packed bytes.
    pub packed: &'a [u8],
}

impl Member<'_> {
    /// Whether this is a folder.
    #[must_use]
    pub fn is_folder(&self) -> bool {
        self.method == Method::Folder
    }

    /// The path, if it stays inside the folder an archive is unpacked into.
    ///
    /// `None` for an empty path, one that starts at a root or names a drive
    /// or volume, and one with a `.`, `..` or empty step.
    #[must_use]
    pub fn safe_path(&self) -> Option<&[u8]> {
        let path = self.path.strip_suffix(b"/").unwrap_or(&self.path);
        let safe = !path.iter().any(|&b| b == b':' || b == b'\\' || b < b' ')
            && path
                .split(|&b| b == b'/')
                .all(|step| !step.is_empty() && step != b"." && step != b"..");
        safe.then_some(path)
    }

    /// Unpack the file and check its CRC.
    ///
    /// # Errors
    ///
    /// [`Error::TooLarge`] if it would be longer than `max_size`,
    /// [`Error::UnsupportedMethod`] if this crate can't unpack its method,
    /// and [`Error::BadData`] or [`Error::BadCrc`] if it is damaged.
    pub fn unpack(&self, max_size: usize) -> Result<Vec<u8>, Error> {
        let size = usize::try_from(self.size)
            .ok()
            .filter(|&size| size <= max_size)
            .ok_or(Error::TooLarge { size: self.size })?;
        let window = |distances, count_bits| lzh::Window {
            distances,
            count_bits,
        };
        let out = match self.method {
            Method::Folder => return Ok(Vec::new()),
            Method::Stored if self.packed.len() == size => self.packed.to_vec(),
            Method::Stored => return Err(Error::BadData),
            Method::Lh1 => lh1::unpack(self.packed, size)?,
            Method::Lh4 | Method::Lh5 => lzh::unpack(self.packed, size, window(14, 4))?,
            Method::Lh6 => lzh::unpack(self.packed, size, window(16, 5))?,
            Method::Lh7 => lzh::unpack(self.packed, size, window(17, 5))?,
            Method::Other(_) => return Err(Error::UnsupportedMethod(self.method)),
        };
        let found = crc::update(0, &out);
        match self.crc {
            Some(stated) if stated != found => Err(Error::BadCrc { stated, found }),
            _ => Ok(out),
        }
    }
}

/// Every file and folder in an archive, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive<'a> {
    /// The files and folders.
    pub members: Vec<Member<'a>>,
}

impl<'a> Archive<'a> {
    /// Read every header in an archive. Nothing is unpacked.
    ///
    /// # Errors
    ///
    /// Any header that can't be read fails the whole archive. To keep the
    /// files before the damage, use [`members`].
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        if !is_lha(data) {
            return Err(Error::NotLha);
        }
        let members = members(data).collect::<Result<_, _>>()?;
        Ok(Self { members })
    }
}

/// Read an archive's headers one at a time, stopping after the first error.
#[must_use]
pub fn members(data: &[u8]) -> Members<'_> {
    Members { data }
}

/// The iterator [`members`] returns.
#[derive(Debug, Clone)]
pub struct Members<'a> {
    data: &'a [u8],
}

impl<'a> Iterator for Members<'a> {
    type Item = Result<Member<'a>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        // A zero byte ends the archive. Some have only the end of the file.
        if self.data.first().is_none_or(|&b| b == 0) {
            return None;
        }
        match header::read(self.data) {
            Ok((member, length)) => {
                self.data = &self.data[length..];
                Some(Ok(member))
            }
            Err(error) => {
                self.data = &[];
                Some(Err(error))
            }
        }
    }
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
