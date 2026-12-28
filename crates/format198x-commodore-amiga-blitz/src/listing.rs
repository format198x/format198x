//! A line as text, as the editor shows it.

use core::ops::Range;
use std::borrow::Cow;

use crate::{Line, Token, TokenKind, Version};

/// A line as text, in pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing<'a> {
    pieces: Vec<Piece<'a>>,
}

impl<'a> Listing<'a> {
    pub(crate) fn new(line: &Line<'a>, version: Version) -> Self {
        let pieces = line.tokens().map(|token| Piece::new(&token, version));
        Self {
            pieces: pieces.collect(),
        }
    }

    /// The pieces, in order: one for each of the line's tokens.
    #[must_use]
    pub fn pieces(&self) -> &[Piece<'a>] {
        &self.pieces
    }

    /// Whether every command has a name.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.pieces.iter().all(Piece::is_named)
    }

    /// The whole line. The program's own characters keep their bytes.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let texts: Vec<&[u8]> = self.pieces.iter().map(Piece::text).collect();
        texts.concat()
    }
}

/// Part of a [`Listing`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece<'a> {
    source: Range<usize>,
    text: Cow<'a, [u8]>,
    named: bool,
}

impl<'a> Piece<'a> {
    fn new(token: &Token<'a>, version: Version) -> Self {
        let (text, named) = match token.kind() {
            TokenKind::Text => (Cow::Borrowed(token.bytes()), true),
            TokenKind::Command(number) => match version.command(number) {
                Some(command) => (Cow::Borrowed(command.name().as_bytes()), true),
                None => (Cow::Owned(format!("?${number:04X}?").into_bytes()), false),
            },
            TokenKind::CutShort(byte) => (Cow::Owned(format!("?${byte:02X}?").into_bytes()), false),
        };
        Self {
            source: token.range(),
            text,
            named,
        }
    }

    /// The bytes of the file that the piece comes from.
    #[must_use]
    pub const fn source(&self) -> &Range<usize> {
        &self.source
    }

    /// The text. A command without a name has its number, as `?$9B01?`.
    #[must_use]
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// Whether the text is what the program says. It is false for a command
    /// that the version has no name for.
    #[must_use]
    pub const fn is_named(&self) -> bool {
        self.named
    }
}
