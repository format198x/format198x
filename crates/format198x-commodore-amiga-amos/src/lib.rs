//! Saved AMOS programs: the parts of the file, and the program as text.
//!
//! AMOS BASIC on the Amiga saves a program as tokens, not text. This crate
//! splits such a file into its header, its tokenised body and the banks after
//! it, and loses nothing. [`AmosFile::records`] then reads the body's lines,
//! [`Line::tokens`] each line's tokens, and [`Lister`] gives a line as text. It
//! does not read the banks.
//!
//! ```text
//! offset  size         field
//! 00      16           header text, starting "AMOS Basic" or "AMOS Pro"
//! 10      4            length of the body, high byte first
//! 14      that length  the tokenised program
//! after   the rest     banks, starting "AmBs"
//! ```
//!
//! Source: the AMOS Professional loader and writer, `+Verif.s`, in the
//! publisher's released source (AOZ Studio, *AMOS Professional Official*).
//!
//! ```
//! use format198x_commodore_amiga_amos::{AmosFile, Family, Lister, NameKind, Record, TokenKind};
//!
//! let mut bytes = b"AMOS Basic V1.3 ".to_vec();
//! bytes.extend(12u32.to_be_bytes());
//! // One line, holding only the name `a`.
//! bytes.extend([6, 1, 0, 6, 0, 0, 2, 0, b'a', 0, 0, 0]);
//! bytes.extend(b"AmBs\0\0");
//!
//! let file = AmosFile::parse(&bytes)?;
//! assert_eq!(file.family(), Family::Basic);
//! assert_eq!(file.banks(), b"AmBs\0\0");
//! let Some(Ok(Record::Line(line))) = file.records().next() else {
//!     panic!("the program has a line");
//! };
//! let kinds: Vec<_> = line.tokens().map(|token| token.kind()).collect();
//! let name = TokenKind::Name {
//!     kind: NameKind::Variable,
//!     name: b"a",
//!     flags: 0,
//! };
//! assert_eq!(kinds, [name, TokenKind::End]);
//! assert_eq!(Lister::default().list(&line).to_bytes(), b"A");
//! # Ok::<(), format198x_commodore_amiga_amos::ParseError>(())
//! ```

#![warn(missing_docs)]

mod body;
mod edition;
mod listing;
mod names;
mod number;
mod others;
mod parameters;
mod token;

use core::fmt;

pub use body::{BodyError, Hidden, HiddenKind, Line, Padding, Record, Records};
pub use edition::Edition;
pub use listing::{
    Command, EXTENSIONS, Extension, Lister, Listing, OTHER_EXTENSIONS, Piece, Spacing, parameters,
};
pub use token::{Base, NameKind, Token, TokenKind, Tokens};

/// Bytes in the header text.
pub const HEADER_LEN: usize = 16;
/// Where the body starts: after the header text and the body's length.
pub const BODY_START: usize = HEADER_LEN + 4;

/// What each family's header starts with, which is all AMOS's loader checks.
const MARKS: [(&[u8], Family); 2] = [(b"AMOS Basic", Family::Basic), (b"AMOS Pro", Family::Pro)];

/// Which of the two header families a file belongs to.
///
/// This is not the edition that saved it. AMOS Professional also saves
/// programs with an `AMOS Basic` header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// The header starts `AMOS Basic`.
    Basic,
    /// The header starts `AMOS Pro`.
    Pro,
}

/// A saved AMOS program, split into its parts. It borrows the file's bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmosFile<'a> {
    family: Family,
    header: &'a [u8; HEADER_LEN],
    body: &'a [u8],
    banks: &'a [u8],
}

impl<'a> AmosFile<'a> {
    /// Splits `bytes`, a whole file, into its parts.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if the bytes do not start as an AMOS program
    /// does, or end before the program does.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ParseError> {
        let family = MARKS
            .iter()
            .find(|(mark, _)| bytes.starts_with(mark))
            .map(|&(_, family)| family);
        let Some(family) = family else {
            return Err(if MARKS.iter().any(|(mark, _)| mark.starts_with(bytes)) {
                ParseError::TooShort { len: bytes.len() }
            } else {
                ParseError::NotAmos
            });
        };
        let short = ParseError::TooShort { len: bytes.len() };
        let (header, rest) = bytes.split_first_chunk().ok_or(short)?;
        let (length, rest) = rest.split_first_chunk().ok_or(short)?;
        let declared = u32::from_be_bytes(*length);
        let (body, banks) = usize::try_from(declared)
            .ok()
            .and_then(|length| rest.split_at_checked(length))
            .ok_or(ParseError::BodyPastEnd {
                declared,
                available: rest.len(),
            })?;
        Ok(Self {
            family,
            header,
            body,
            banks,
        })
    }

    /// Which family the header belongs to.
    #[must_use]
    pub const fn family(&self) -> Family {
        self.family
    }

    /// The header text, as stored. It names a version, but not reliably the
    /// one that saved the file.
    #[must_use]
    pub const fn header(&self) -> &'a [u8; HEADER_LEN] {
        self.header
    }

    /// The tokenised program, unread. It starts at [`BODY_START`].
    #[must_use]
    pub const fn body(&self) -> &'a [u8] {
        self.body
    }

    /// The program's lines, in order, and anything between them that is not a
    /// line. Together the records hold every byte of the body.
    #[must_use]
    pub const fn records(&self) -> Records<'a> {
        Records::new(self.body)
    }

    /// Everything after the body, unread and unchecked: the program's banks,
    /// normally starting `AmBs`.
    #[must_use]
    pub const fn banks(&self) -> &'a [u8] {
        self.banks
    }
}

/// Why a file could not be split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The file starts with neither `AMOS Basic` nor `AMOS Pro`.
    NotAmos,
    /// The file ends before its body starts.
    TooShort {
        /// Bytes present.
        len: usize,
    },
    /// The body runs past the end of the file, which has been cut short.
    BodyPastEnd {
        /// The body's length, as the file gives it.
        declared: u32,
        /// Bytes there are after the length.
        available: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAmos => write!(
                f,
                "this is not a saved AMOS program: it starts with neither \"AMOS Basic\" nor \
                 \"AMOS Pro\""
            ),
            Self::TooShort { len } => write!(
                f,
                "file too short: {len} bytes, and a saved AMOS program has at least {BODY_START}"
            ),
            Self::BodyPastEnd {
                declared,
                available,
            } => write!(
                f,
                "file cut short: the program is {declared} bytes, but only {available} are there"
            ),
        }
    }
}

impl core::error::Error for ParseError {}
