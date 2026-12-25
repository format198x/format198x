//! The tokenised body: its lines, and the procedures whose insides cannot be
//! read as lines.
//!
//! ```text
//! line   1 byte   length of the whole line, in 2-byte words
//!        1 byte   indentation
//!        ...      tokens
//!        2 bytes  end of the line, normally 0
//! ```
//!
//! A line that starts with [`PROCEDURE`] gives the length of the procedure and
//! its flags. When a flag says the inside is machine code, or scrambled, that
//! length leads to the procedure's `End Proc` line.
//!
//! Source: `Tk_SizeL`, `Tk_FindA` and `ProCode` in AMOS Professional's
//! `+Verif.s`.

use core::fmt;

use crate::BODY_START;
use crate::token::{END_PROC, PROCEDURE, Tokens, word};

/// A line's length and indentation bytes.
const LINE_HEAD: usize = 2;
/// The shortest line: its two leading bytes and its end word.
const MIN_LINE: usize = LINE_HEAD + 2;
/// From the start of a procedure's line to the point its length counts from.
const PROCEDURE_BASE: usize = 8;
/// Where a procedure's flags are in its line.
const PROCEDURE_FLAGS: usize = 10;
/// The procedure's inside is machine code.
const MACHINE_CODE: u8 = 0x10;
/// The procedure is locked, and its inside is scrambled now.
const LOCKED: u8 = 0x60;

/// One part of a program's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Record<'a> {
    /// A line of the program.
    Line(Line<'a>),
    /// The inside of a procedure that is not stored as readable lines. The
    /// lines before and after it are its `Procedure` and `End Proc`.
    Hidden(Hidden<'a>),
    /// Zero bytes after the last line. Some programs have a few.
    Padding(Padding<'a>),
}

impl<'a> Record<'a> {
    /// Where the record starts, counted from the start of the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        match self {
            Self::Line(line) => line.offset,
            Self::Hidden(hidden) => hidden.offset,
            Self::Padding(padding) => padding.offset,
        }
    }

    /// The record's bytes, as stored.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        match self {
            Self::Line(line) => line.bytes,
            Self::Hidden(hidden) => hidden.bytes,
            Self::Padding(padding) => padding.bytes,
        }
    }
}

/// A line of a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    offset: usize,
    bytes: &'a [u8],
}

impl<'a> Line<'a> {
    /// Where the line starts, counted from the start of the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The whole line as stored, from its length byte to its end word.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// The stored indentation. AMOS lists a line with one space fewer than
    /// this, and none for 0 or 1.
    #[must_use]
    pub fn indent(&self) -> u8 {
        self.bytes.get(1).copied().unwrap_or(0)
    }

    /// The line's tokens, in order. Together they hold every byte after the
    /// two that start the line.
    #[must_use]
    pub fn tokens(&self) -> Tokens<'a> {
        let tokens = self.bytes.get(LINE_HEAD..).unwrap_or_default();
        Tokens::new(self.offset + LINE_HEAD, tokens)
    }

    /// The line's first token code.
    fn first_code(&self) -> Option<u16> {
        word(self.bytes, LINE_HEAD)
    }

    /// If this line starts a procedure with a hidden inside, why it is hidden
    /// and how far from the line's start the inside ends.
    fn hides(&self) -> Option<(HiddenKind, u32)> {
        if self.first_code() != Some(PROCEDURE) {
            return None;
        }
        let flags = *self.bytes.get(PROCEDURE_FLAGS)?;
        let kind = if flags & MACHINE_CODE != 0 {
            HiddenKind::MachineCode
        } else if flags & LOCKED == LOCKED {
            HiddenKind::Locked
        } else {
            return None;
        };
        let length = self.bytes.get(4..)?.first_chunk()?;
        Some((kind, u32::from_be_bytes(*length)))
    }
}

/// The inside of a procedure that is not stored as readable lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hidden<'a> {
    offset: usize,
    bytes: &'a [u8],
    kind: HiddenKind,
}

impl<'a> Hidden<'a> {
    /// Where the inside starts, counted from the start of the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The inside, as stored.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Why it cannot be read as lines.
    #[must_use]
    pub const fn kind(&self) -> HiddenKind {
        self.kind
    }
}

/// Why the inside of a procedure cannot be read as lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HiddenKind {
    /// It is machine code, such as the AMOS compiler makes.
    MachineCode,
    /// Its author locked it, so its tokens are stored scrambled. This crate
    /// does not unlock it.
    Locked,
}

/// Zero bytes after the last line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Padding<'a> {
    offset: usize,
    bytes: &'a [u8],
}

/// Reads a body's records in order.
///
/// After an error it stops, and [`Records::unread`] gives the bytes left.
#[derive(Clone, Debug)]
pub struct Records<'a> {
    offset: usize,
    rest: &'a [u8],
    hidden: Option<(HiddenKind, usize)>,
    stopped: bool,
}

impl<'a> Records<'a> {
    pub(crate) const fn new(body: &'a [u8]) -> Self {
        Self {
            offset: BODY_START,
            rest: body,
            hidden: None,
            stopped: false,
        }
    }

    /// The bytes no record has covered yet.
    #[must_use]
    pub const fn unread(&self) -> &'a [u8] {
        self.rest
    }

    /// Takes the next `len` bytes, and says where they were.
    fn take(&mut self, len: usize) -> Option<(usize, &'a [u8])> {
        let (bytes, rest) = self.rest.split_at_checked(len)?;
        let offset = self.offset;
        self.rest = rest;
        self.offset += len;
        Some((offset, bytes))
    }

    fn read(&mut self) -> Result<Option<Record<'a>>, BodyError> {
        let offset = self.offset;
        if let Some((kind, len)) = self.hidden.take()
            && let Some((offset, bytes)) = self.take(len)
        {
            return Ok(Some(Record::Hidden(Hidden {
                offset,
                bytes,
                kind,
            })));
        }
        let Some(&words) = self.rest.first() else {
            return Ok(None);
        };
        if words == 0 {
            if self.rest.iter().any(|&byte| byte != 0) {
                return Err(BodyError::BytesAfterEnd { offset });
            }
            let (offset, bytes) = (offset, self.rest);
            self.rest = &[];
            return Ok(Some(Record::Padding(Padding { offset, bytes })));
        }
        let len = usize::from(words) * 2;
        if len < MIN_LINE {
            return Err(BodyError::LineTooShort { offset });
        }
        let available = self.rest.len();
        let line = self.rest.get(..len).ok_or(BodyError::LinePastEnd {
            offset,
            len,
            available,
        })?;
        let line = Line {
            offset,
            bytes: line,
        };
        if let Some((kind, length)) = line.hides() {
            let inside = self.inside(len, length);
            let inside = inside.ok_or(BodyError::ProcedureLength { offset, length })?;
            self.hidden = (inside > 0).then_some((kind, inside));
        }
        self.take(len);
        Ok(Some(Record::Line(line)))
    }

    /// The size of a hidden inside, if `length` leads to an `End Proc` line.
    /// The procedure's own line, `line` bytes long, is next to be read.
    fn inside(&self, line: usize, length: u32) -> Option<usize> {
        let end = usize::try_from(length).ok()?.checked_add(PROCEDURE_BASE)?;
        let code = word(self.rest.get(end..)?, LINE_HEAD)?;
        (code == END_PROC).then(|| end.checked_sub(line)).flatten()
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Result<Record<'a>, BodyError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.stopped {
            return None;
        }
        let record = self.read().transpose();
        self.stopped = !matches!(record, Some(Ok(_)));
        record
    }
}

impl core::iter::FusedIterator for Records<'_> {}

/// Why the rest of a body could not be read. Offsets are counted from the
/// start of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BodyError {
    /// A line's length is too small to be a line.
    LineTooShort {
        /// Where the line starts.
        offset: usize,
    },
    /// A line runs past the end of the body.
    LinePastEnd {
        /// Where the line starts.
        offset: usize,
        /// Its length in bytes, as stored.
        len: usize,
        /// Bytes left in the body.
        available: usize,
    },
    /// The program ends, but more than zero bytes follow.
    BytesAfterEnd {
        /// Where the program ends.
        offset: usize,
    },
    /// The length of a procedure whose inside is hidden does not lead to an
    /// `End Proc` line.
    ProcedureLength {
        /// Where the procedure's line starts.
        offset: usize,
        /// The length, as stored.
        length: u32,
    },
}

impl fmt::Display for BodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineTooShort { offset } => write!(f, "the line at byte {offset} is too short"),
            Self::LinePastEnd {
                offset,
                len,
                available,
            } => write!(
                f,
                "the line at byte {offset} is {len} bytes, but the program has only {available} left"
            ),
            Self::BytesAfterEnd { offset } => write!(
                f,
                "the program ends at byte {offset}, but is not followed by zeros"
            ),
            Self::ProcedureLength { offset, length } => write!(
                f,
                "the procedure at byte {offset} is hidden, and its length, {length}, does not lead \
                 to its End Proc"
            ),
        }
    }
}

impl core::error::Error for BodyError {}
