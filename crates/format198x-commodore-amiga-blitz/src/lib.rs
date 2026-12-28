//! Saved Blitz Basic 2 programs: their lines, and the program as text.
//!
//! Blitz Basic 2 on the Amiga saves a program with a number in place of each
//! command. This crate finds those numbers, names them, and loses nothing. The
//! file has no header:
//!
//! ```text
//! $00 or $0A       the end of a line
//! $80 to $FF, any  a command: its number, high byte first
//! anything else    a character of the program
//! ```
//!
//! A command's number is `$8000`, plus 128 for each number of its library, plus
//! its place there. The compiler's own words are in library 0, and go on into
//! library 1.
//!
//! Source: the editor's `readline` and `detok`, in the released source of
//! Blitz Basic 2 (Mark Sibly and Simon Armstrong, `src215/ted.s`).
//!
//! ```
//! use format198x_commodore_amiga_blitz::{Program, TokenKind, Version};
//!
//! let program = Program::new(b"\x80\x0B a=1 \x80\x21 \x80\x02\0");
//! let line = program.lines().next().expect("a line");
//! let first = line.tokens().next().expect("a token");
//! assert_eq!(first.kind(), TokenKind::Command(0x800B));
//!
//! let listing = line.list(Version::BlitzBasic2_10);
//! assert!(listing.is_complete());
//! assert_eq!(listing.to_bytes(), b"If a=1 Then End");
//! ```

#![warn(missing_docs)]

mod commands;
mod listing;
mod version;

use core::ops::Range;

pub use listing::{Listing, Piece};
pub use version::{Command, Form, Version};

/// The first byte of a command has this bit. No other byte of a program does.
const COMMAND: u8 = 0x80;

/// A saved program. It borrows the file's bytes.
///
/// The file has no mark to say what it is, so any bytes make a program. A
/// program saved as plain text reads as one without commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program<'a> {
    bytes: &'a [u8],
}

impl<'a> Program<'a> {
    /// The program in `bytes`, a whole file.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    /// The whole file.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// The lines, in order. Together they hold every byte of the file.
    #[must_use]
    pub const fn lines(&self) -> Lines<'a> {
        Lines {
            bytes: self.bytes,
            offset: 0,
        }
    }
}

/// How a line ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineEnd {
    /// A zero byte, as the editor saves it.
    Zero,
    /// A newline, as in plain text. The editor accepts this too.
    Newline,
    /// Nothing: the file stops here.
    EndOfFile,
}

/// The lines of a [`Program`].
#[derive(Clone, Debug)]
pub struct Lines<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Iterator for Lines<'a> {
    type Item = Line<'a>;

    fn next(&mut self) -> Option<Line<'a>> {
        let rest = self.bytes.get(self.offset..).filter(|r| !r.is_empty())?;
        let mut length = 0;
        let end = loop {
            match rest.get(length) {
                None => break LineEnd::EndOfFile,
                Some(0) => break LineEnd::Zero,
                Some(b'\n') => break LineEnd::Newline,
                // The second byte of a command can have any value.
                Some(&byte) if byte & COMMAND != 0 => length += 2,
                Some(_) => length += 1,
            }
        };
        let length = length.min(rest.len());
        let (bytes, _) = rest.split_at(length);
        let offset = self.offset;
        self.offset += length + usize::from(end != LineEnd::EndOfFile);
        Some(Line { bytes, offset, end })
    }
}

/// A line of a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    bytes: &'a [u8],
    offset: usize,
    end: LineEnd,
}

impl<'a> Line<'a> {
    /// Where the line starts in the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The line as saved, without its end.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// How the line ends.
    #[must_use]
    pub const fn end(&self) -> LineEnd {
        self.end
    }

    /// The line's commands and the text between them, in order. Together they
    /// hold every byte of the line.
    #[must_use]
    pub const fn tokens(&self) -> Tokens<'a> {
        Tokens {
            bytes: self.bytes,
            offset: self.offset,
        }
    }

    /// The line as text, with the names that `version` has.
    #[must_use]
    pub fn list(&self, version: Version) -> Listing<'a> {
        Listing::new(self, version)
    }
}

/// The tokens of a [`Line`].
#[derive(Clone, Debug)]
pub struct Tokens<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let (length, kind) = match *self.bytes {
            [] => return None,
            [high, low, ..] if high & COMMAND != 0 => {
                (2, TokenKind::Command(u16::from_be_bytes([high, low])))
            }
            [high] if high & COMMAND != 0 => (1, TokenKind::CutShort(high)),
            _ => {
                let end = self.bytes.iter().position(|byte| byte & COMMAND != 0);
                (end.unwrap_or(self.bytes.len()), TokenKind::Text)
            }
        };
        let (bytes, rest) = self.bytes.split_at(length);
        let offset = self.offset;
        self.bytes = rest;
        self.offset += length;
        Some(Token {
            bytes,
            offset,
            kind,
        })
    }
}

/// A command, or the text between two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'a> {
    bytes: &'a [u8],
    offset: usize,
    kind: TokenKind,
}

impl<'a> Token<'a> {
    /// Where the token starts in the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// Where the token is in the file.
    #[must_use]
    pub const fn range(&self) -> Range<usize> {
        self.offset..self.offset + self.bytes.len()
    }

    /// The token as saved.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// What the token is.
    #[must_use]
    pub const fn kind(&self) -> TokenKind {
        self.kind
    }
}

/// What a [`Token`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// Characters of the program, as they are.
    Text,
    /// A command, by its number. [`Version::command`] gives its name.
    Command(u16),
    /// The first byte of a command, at the end of a file that was cut short.
    CutShort(u8),
}
