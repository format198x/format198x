//! Locomotive BASIC tokeniser and lister, for the Amstrad CPC.
//!
//! Converts a numbered text listing into the bytes BASIC keeps in memory,
//! and lists those bytes back out the way the machine's own LIST prints them.
//! The result is the program alone: a cassette or disc container is for
//! another crate.
//!
//! There are two versions. [`Basic::V1_0`] is the CPC 464's, and
//! [`Basic::V1_1`] the CPC 664's and 6128's, which adds words such as `FILL`
//! and `FRAME`. A program that uses none of the new words runs on both.
//!
//! The rules are the ROMs' own. [`lex_line`] takes the same steps in the
//! same order as the tokeniser at `&DFA4` in BASIC 1.1, so names that start
//! with a keyword (`TOTAL`), numbers with spaces in them and line numbers
//! after GOTO are stored as the machine stores them. A real number is
//! rounded as the machine rounds it, to the last bit.
//!
//! # The pound sign
//!
//! The CPC keeps `£` at code `&A3`. It belongs in strings and remarks:
//! anywhere else both versions drop it without a word, except that BASIC 1.0
//! keeps it in DATA. This crate does the same, and gives a [`Piece`] with no
//! bytes for each one dropped.

mod error;
mod list;
mod real;
mod tokens;

use std::collections::BTreeMap;

pub use error::ListingError;
pub use list::{list, list_line, listed_form};
use real::{Decimal, Number};

/// Where BASIC keeps a program.
const PROGRAM_START: usize = 0x0170;

/// The most a program can occupy: up to `HIMEM`, `&AB7F` on a CPC that has
/// just been switched on.
const LONGEST_PROGRAM: usize = 0xAB80 - PROGRAM_START;

/// The most bytes a line can store, without its header or closing zero.
/// BASIC stops with `Line too long` at the 300th.
const LONGEST_BODY: usize = 299;

/// The longest line BASIC can read, in characters, with its number.
const LONGEST_LINE: usize = 255;

/// The byte before a function's token.
const FUNCTION: u8 = 0xFF;
const COLON: u8 = 0x01;
const REMARK: u8 = 0xC0;
const REM: u8 = 0xC5;
const ELSE: u8 = 0x97;
const FN: u8 = 0xE4;

/// Keywords whose text is stored as typed, up to a colon (`&E012`): DATA,
/// DEFINT, DEFSTR and DEFREAL.
const AS_TYPED: [u8; 4] = [0x8C, 0x8E, 0x90, 0x8F];

/// Keywords that line numbers follow (`&E0C3`): RESTORE, AUTO, RENUM,
/// DELETE, EDIT, RESUME, ERL, ELSE, RUN, LIST, GOTO, GOSUB and THEN.
const BEFORE_LINE_NUMBERS: [u8; 13] = [
    0xC7, 0x81, 0xC6, 0x92, 0x96, 0xC8, 0xE3, 0x97, 0xCA, 0xA7, 0xA0, 0x9F, 0xEB,
];

/// A version of Locomotive BASIC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Basic {
    /// BASIC 1.0, in the CPC 464.
    V1_0,
    /// BASIC 1.1, in the CPC 664 and 6128.
    V1_1,
}

/// A tokenised BASIC program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicProgram {
    /// The bytes from `&0170`: each line as its length and its number (both
    /// low byte first), its stored text and a zero, then two zeros to end
    /// the program.
    pub bytes: Vec<u8>,
}

/// One stored piece of a line's text, with where it came from in the source.
///
/// Concatenating the `bytes` of a line's pieces gives the stored text,
/// without the line's header or closing zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// What sort of text this piece is.
    pub kind: PieceKind,
    /// The bytes this piece stores. Empty for a character BASIC drops.
    pub bytes: Vec<u8>,
    /// 0-based byte offset of the piece within the line's text. Add
    /// [`LexLine::body_column`] for the offset in the source line.
    pub column: usize,
    /// The source text the piece came from, as typed.
    pub text: String,
}

/// What sort of text a [`Piece`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PieceKind {
    /// A keyword stored as this token. Its text may be `?` for PRINT or `'`
    /// for REM, or hold extra spaces, as `GO TO` can.
    Keyword(u8),
    /// A function stored as `&FF` and this token.
    Function(u8),
    /// A line number after GOTO, GOSUB, THEN and the like.
    LineNumber(u16),
    /// A variable or function name, with any `!`, `%` or `$` that ends it.
    Name,
    /// A `|` command's name, with its bar. It is stored in capitals.
    Command,
    /// A decimal number, or digits stored as they are.
    Number,
    /// A hexadecimal number, `&FF` or `&HFF`.
    Hex,
    /// A binary number, `&X101`.
    Binary,
    /// A string literal with its quotation marks. The closing one may be
    /// missing at the end of a line.
    Str,
    /// Text stored as typed: a remark, or what follows DATA or DEFINT.
    Literal,
    /// One stored space.
    Space,
    /// Any other symbol, such as `:`, `(` or `<=`.
    Punct,
}

/// A listing line split into its number and pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexLine {
    /// The line number, 1 to 65535.
    pub number: u16,
    /// 0-based byte offset within the source line of the text after the
    /// number, and after the one space BASIC drops there.
    pub body_column: usize,
    /// The text's pieces, in source order.
    pub pieces: Vec<Piece>,
}

/// Tokenises a text listing into the bytes this version of BASIC stores.
///
/// Blank source lines are skipped, and every other line must start with a
/// line number. Lines are stored in number order whatever order the source
/// gives them in, as the machine stores them.
///
/// # Errors
///
/// Returns an error if a line has no number, a number out of range, a number
/// already used or no text, if it holds a character this crate has no CPC
/// code for or a number BASIC cannot hold, if it is too long, or if the
/// program would not fit in memory.
pub fn tokenise(basic: Basic, source: &str) -> Result<BasicProgram, ListingError> {
    let mut lines: BTreeMap<u16, Vec<u8>> = BTreeMap::new();
    for (index, raw) in source.lines().enumerate() {
        if raw.trim().is_empty() {
            continue;
        }
        let lexed = lex_line(basic, raw).map_err(|e| ListingError::new(index + 1, e.message))?;
        if lines.contains_key(&lexed.number) {
            return Err(ListingError::new(
                index + 1,
                format!(
                    "line {} appears twice; edit its existing line",
                    lexed.number
                ),
            ));
        }
        lines.insert(lexed.number, stored_text(&lexed));
    }

    let size = 2 + lines.values().map(|text| 5 + text.len()).sum::<usize>();
    if size > LONGEST_PROGRAM {
        return Err(ListingError::new(
            0,
            format!(
                "program is {size} bytes, more than the {LONGEST_PROGRAM} bytes a CPC has \
                 for one (&0170-&AB7F)"
            ),
        ));
    }

    let mut bytes = Vec::with_capacity(size);
    for (number, text) in &lines {
        // Cannot truncate: lex_line refuses text over LONGEST_BODY.
        bytes.extend_from_slice(&((5 + text.len()) as u16).to_le_bytes());
        bytes.extend_from_slice(&number.to_le_bytes());
        bytes.extend_from_slice(text);
        bytes.push(0);
    }
    bytes.extend_from_slice(&[0, 0]);
    Ok(BasicProgram { bytes })
}

/// The bytes a line's pieces store.
pub(crate) fn stored_text(line: &LexLine) -> Vec<u8> {
    line.pieces
        .iter()
        .flat_map(|piece| piece.bytes.iter().copied())
        .collect()
}

/// Lex one listing line into its number and positioned pieces.
///
/// BASIC drops one space after the line number and stores any others, so the
/// pieces start with a [`PieceKind::Space`] when the listing has two there.
/// Spaces at the end of the source line are dropped.
///
/// # Errors
///
/// Returns an error for a missing or out-of-range line number, a line with
/// no text (typing one deletes that line on the machine), a character with
/// no CPC code, a number BASIC cannot hold, or a line that is too long. A
/// single line has no source context, so the error's `line` is 0;
/// [`tokenise`] and [`listed_form`] fill it in.
pub fn lex_line(basic: Basic, line: &str) -> Result<LexLine, ListingError> {
    let fail = |message: String| Err(ListingError::new(0, message));
    let trimmed = line.trim_end();
    let text = trimmed.trim_start();
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return fail(format!("expected a line number, got: {text}"));
    }
    let Some(number) = text[..digits].parse().ok().filter(|n| *n > 0) else {
        return fail(format!(
            "line number {} out of range (1-65535)",
            &text[..digits]
        ));
    };
    let body = &text[digits..];
    if body.is_empty() {
        return fail(format!(
            "line {number} has no text; typing it on the machine deletes that line"
        ));
    }
    let length = text.chars().count();
    if length > LONGEST_LINE {
        return fail(format!(
            "line {number} is {length} characters, more than the {LONGEST_LINE} BASIC can read"
        ));
    }
    let body = body.strip_prefix(' ').unwrap_or(body);
    let pieces = Lexer::new(basic, body)?.run()?;
    let stored: usize = pieces.iter().map(|p| p.bytes.len()).sum();
    if stored > LONGEST_BODY {
        return fail(format!(
            "line {number} stores {stored} bytes, more than the {LONGEST_BODY} BASIC allows"
        ));
    }
    Ok(LexLine {
        number,
        body_column: trimmed.len() - body.len(),
        pieces,
    })
}

/// Whether BASIC counts a character as part of a name (`&FF9C`).
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'.'
}

/// What digits are at this point in a line (`&AE20` in the ROM's memory).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Digits {
    /// A number.
    Number,
    /// A line number: after GOTO, and on past its commas.
    LineNumber,
    /// Characters like any other: after a name, until a symbol.
    Text,
}

/// The ROM tokeniser's state as it crosses a line.
struct Lexer<'a> {
    basic: Basic,
    source: &'a str,
    /// The line in the CPC's character codes.
    bytes: Vec<u8>,
    /// Where each of `bytes` starts in `source`, and the end.
    offsets: Vec<usize>,
    pos: usize,
    digits: Digits,
    pieces: Vec<Piece>,
}

impl<'a> Lexer<'a> {
    fn new(basic: Basic, source: &'a str) -> Result<Self, ListingError> {
        let mut bytes = Vec::with_capacity(source.len());
        let mut offsets = Vec::with_capacity(source.len() + 1);
        for (offset, ch) in source.char_indices() {
            bytes.push(match ch {
                '£' => 0xA3,
                ' '..='~' => ch as u8,
                _ => {
                    return Err(ListingError::new(
                        0,
                        format!("{ch:?} is not a character this can store for the CPC"),
                    ));
                }
            });
            offsets.push(offset);
        }
        offsets.push(source.len());
        Ok(Self {
            basic,
            source,
            bytes,
            offsets,
            pos: 0,
            digits: Digits::Number,
            pieces: Vec::new(),
        })
    }

    /// The character at `at`, or zero past the end, as the ROM has it.
    fn at(&self, at: usize) -> u8 {
        self.bytes.get(at).copied().unwrap_or(0)
    }

    /// The first place from `at` that is not a space.
    fn past_spaces(&self, mut at: usize) -> usize {
        while self.at(at) == b' ' {
            at += 1;
        }
        at
    }

    /// The first place from `at` that is not part of a name.
    fn past_name(&self, mut at: usize) -> usize {
        while is_name_byte(self.at(at)) {
            at += 1;
        }
        at
    }

    /// Store everything up to `end` as `bytes`.
    fn store_as(&mut self, kind: PieceKind, end: usize, bytes: Vec<u8>) {
        let (start, stop) = (self.offsets[self.pos], self.offsets[end]);
        self.pieces.push(Piece {
            kind,
            bytes,
            column: start,
            text: self.source[start..stop].to_owned(),
        });
        self.pos = end;
    }

    /// Store everything up to `end` as it is.
    fn store(&mut self, kind: PieceKind, end: usize) {
        let bytes = self.bytes[self.pos..end].to_vec();
        self.store_as(kind, end, bytes);
    }

    fn run(mut self) -> Result<Vec<Piece>, ListingError> {
        while self.pos < self.bytes.len() {
            match self.at(self.pos) {
                b' ' => self.store(PieceKind::Space, self.pos + 1),
                b'"' => self.string(),
                b'&' => self.based_number()?,
                b'|' => self.command(),
                b'0'..=b'9' | b'.' => self.number()?,
                byte if byte.is_ascii_alphabetic() => self.word(),
                byte if byte >= 0x80 => {
                    self.store_as(PieceKind::Punct, self.pos + 1, Vec::new());
                }
                _ => self.symbol(),
            }
        }
        Ok(self.pieces)
    }

    fn string(&mut self) {
        let mut end = self.pos + 1;
        while end < self.bytes.len() && self.at(end) != b'"' {
            end += 1;
        }
        self.store(PieceKind::Str, (end + 1).min(self.bytes.len()));
    }

    /// A `|` command, with its name in capitals and the last letter marked.
    fn command(&mut self) {
        let end = self.past_name(self.pos + 1);
        let mut bytes = vec![b'|', 0];
        bytes.extend(
            self.bytes[self.pos + 1..end]
                .iter()
                .map(u8::to_ascii_uppercase),
        );
        if let Some(last) = bytes.last_mut() {
            *last |= 0x80;
        }
        self.store_as(PieceKind::Command, end, bytes);
        self.digits = Digits::Number;
    }

    /// Store everything left without looking for keywords.
    fn rest_as_typed(&mut self) {
        if self.pos < self.bytes.len() {
            self.store(PieceKind::Literal, self.bytes.len());
        }
    }

    /// Store what follows DATA or DEFINT, up to a colon outside quotation
    /// marks. BASIC 1.1 drops a pound sign here, and 1.0 keeps it.
    fn data(&mut self) {
        let mut quoted = false;
        let mut end = self.pos;
        while end < self.bytes.len() && (quoted || self.at(end) != b':') {
            quoted ^= self.at(end) == b'"';
            end += 1;
        }
        if end == self.pos {
            return;
        }
        let mut quoted = false;
        let mut bytes = self.bytes[self.pos..end].to_vec();
        bytes.retain(|b| {
            quoted ^= *b == b'"';
            quoted || *b < 0x80 || self.basic == Basic::V1_0
        });
        self.store_as(PieceKind::Literal, end, bytes);
    }

    fn word(&mut self) {
        let Some((token, end)) = self.keyword() else {
            self.name();
            return;
        };
        if token < 0x80 {
            self.store_as(PieceKind::Function(token), end, vec![FUNCTION, token]);
            self.digits = Digits::Number;
            return;
        }
        // ELSE is stored with the colon it stands in for.
        let bytes = if token == ELSE {
            vec![COLON, token]
        } else {
            vec![token]
        };
        self.store_as(PieceKind::Keyword(token), end, bytes);
        self.digits = if BEFORE_LINE_NUMBERS.contains(&token) {
            Digits::LineNumber
        } else {
            Digits::Number
        };
        if token == REM {
            self.rest_as_typed();
        } else if AS_TYPED.contains(&token) {
            self.data();
        }
    }

    /// The keyword here, and where it ends. The ROM takes the first entry
    /// that fits, then gives up on the whole word if more of a name follows.
    fn keyword(&self) -> Option<(u8, usize)> {
        let (keyword, end) = self
            .basic
            .keywords()
            .find_map(|k| Some((k, self.matches(k.text)?)))?;
        let name_follows = is_name_byte(self.at(end));
        if keyword.text.ends_with('$') || keyword.token == FN || !name_follows {
            Some((keyword.token, end))
        } else {
            None
        }
    }

    /// Where the text ends if `entry` is here, in capitals or not.
    fn matches(&self, entry: &str) -> Option<usize> {
        entry.bytes().try_fold(self.pos, |at, wanted| match wanted {
            b'~' | b' ' => Some(self.past_spaces(at)),
            _ if self.at(at).to_ascii_uppercase() == wanted => Some(at + 1),
            _ => None,
        })
    }

    /// A variable: a byte for its type, two that BASIC fills in when the
    /// program runs, then its name with the last letter marked.
    fn name(&mut self) {
        let end = self.past_name(self.pos);
        let (kind, suffix) = match self.at(end) {
            b'%' => (0x02, 1),
            b'$' => (0x03, 1),
            b'!' => (0x04, 1),
            _ => (0x0D, 0),
        };
        let mut bytes = vec![kind, 0, 0];
        bytes.extend_from_slice(&self.bytes[self.pos..end]);
        if let Some(last) = bytes.last_mut() {
            *last |= 0x80;
        }
        self.store_as(PieceKind::Name, end + suffix, bytes);
        self.digits = Digits::Text;
    }

    fn symbol(&mut self) {
        let byte = self.at(self.pos);
        let (token, end) = match byte {
            b'?' => (0xBF, self.pos + 1),
            _ => self
                .basic
                .symbols()
                .iter()
                .find_map(|(text, token)| Some((*token, self.matches(text)?)))
                .unwrap_or((byte, self.pos + 1)),
        };
        if token == REMARK {
            self.store_as(PieceKind::Keyword(token), end, vec![COLON, token]);
            self.rest_as_typed();
            return;
        }
        let kind = match byte {
            b'?' => PieceKind::Keyword(token),
            _ => PieceKind::Punct,
        };
        self.store_as(kind, end, vec![token]);
        // A list of line numbers carries on past its commas, but not past
        // these.
        if matches!(token, COLON | b'#' | 0xBF) || self.digits == Digits::Text {
            self.digits = Digits::Number;
        }
    }

    /// Digits, by what they mean here.
    fn number(&mut self) -> Result<(), ListingError> {
        match self.digits {
            Digits::Number => return self.decimal(),
            // Looking for a line number, BASIC 1.0 lets a point by. 1.1 looks
            // for the end of a number that is not there, and gives up.
            Digits::LineNumber if self.at(self.pos) == b'.' && self.basic == Basic::V1_1 => {
                return Err(ListingError::new(
                    0,
                    "BASIC 1.1 stops with `Line too long` at a point where it wants a line number",
                ));
            }
            Digits::LineNumber if self.at(self.pos) != b'.' => {
                let mut end = self.pos;
                while self.at(end).is_ascii_digit() {
                    end += 1;
                }
                let text = &self.source[self.offsets[self.pos]..self.offsets[end]];
                match text.parse() {
                    Ok(number) if number > 0 => {
                        let [low, high] = u16::to_le_bytes(number);
                        let kind = PieceKind::LineNumber(number);
                        self.store_as(kind, end, vec![0x1E, low, high]);
                    }
                    _ => self.store(PieceKind::Number, end),
                }
            }
            _ => self.store(PieceKind::Number, self.pos + 1),
        }
        Ok(())
    }

    /// A decimal number. The ROM allows spaces anywhere inside one.
    fn decimal(&mut self) -> Result<(), ListingError> {
        let mut at = self.pos;
        if self.at(at) == b'.' && !self.at(self.past_spaces(at + 1)).is_ascii_digit() {
            self.store(PieceKind::Number, at + 1);
            return Ok(());
        }
        let mut number = Decimal::default();
        at = self.digits(at, &mut number);
        if self.at(self.past_spaces(at)) == b'.' {
            number.point();
            at = self.digits(self.past_spaces(at) + 1, &mut number);
        }
        at = self.exponent(at, &mut number);
        let bytes = match number.finish() {
            Ok(Number::Integer(value)) => integer(value),
            Ok(Number::Real(value)) => {
                let mut bytes = vec![0x1F];
                bytes.extend_from_slice(&value);
                bytes
            }
            Err(real::Overflow) => return Err(self.too_big(at)),
        };
        self.store_as(PieceKind::Number, at, bytes);
        Ok(())
    }

    /// Take digits from `at`, and give back where they end.
    fn digits(&self, mut at: usize, number: &mut Decimal) -> usize {
        loop {
            let next = self.past_spaces(at);
            let byte = self.at(next);
            if !byte.is_ascii_digit() {
                return at;
            }
            number.digit(byte - b'0');
            at = next + 1;
        }
    }

    /// Take an exponent from `at`, if there is one.
    fn exponent(&self, at: usize, number: &mut Decimal) -> usize {
        let letter = self.past_spaces(at);
        if !self.at(letter).eq_ignore_ascii_case(&b'E') {
            return at;
        }
        let sign = self.past_spaces(letter + 1);
        let start = match self.at(sign) {
            b'+' | b'-' => self.past_spaces(sign + 1),
            _ => sign,
        };
        let mut end = start;
        let mut size = Some(0u16);
        while self.at(end).is_ascii_digit() {
            let digit = u16::from(self.at(end) - b'0');
            size = size.map(|s| s * 10 + digit).filter(|s| *s < 100);
            end += 1;
        }
        if end == start {
            return at;
        }
        number.exponent(size, self.at(sign) == b'-');
        end
    }

    /// `&X` and binary digits, or `&` or `&H` and hexadecimal ones.
    fn based_number(&mut self) -> Result<(), ListingError> {
        let mut at = self.past_spaces(self.pos + 1);
        let (kind, base, token) = match self.at(at).to_ascii_uppercase() {
            b'X' => (PieceKind::Binary, 2, 0x1B),
            _ => (PieceKind::Hex, 16, 0x1C),
        };
        if matches!(self.at(at).to_ascii_uppercase(), b'X' | b'H') {
            at = self.past_spaces(at + 1);
        }
        let start = at;
        let mut value = Some(0u16);
        while let Some(digit) = char::from(self.at(at)).to_digit(base) {
            value = value
                .and_then(|v| v.checked_mul(base as u16))
                .and_then(|v| v.checked_add(digit as u16));
            at += 1;
        }
        if at == start {
            self.store(kind, at);
            return Ok(());
        }
        let Some(value) = value else {
            return Err(self.too_big(at));
        };
        let [low, high] = value.to_le_bytes();
        self.store_as(kind, at, vec![token, low, high]);
        Ok(())
    }

    fn too_big(&self, end: usize) -> ListingError {
        let text = &self.source[self.offsets[self.pos]..self.offsets[end]];
        ListingError::new(0, format!("{text} is too big for BASIC to hold"))
    }
}

/// How BASIC stores a whole number, in as few bytes as it can.
fn integer(value: u16) -> Vec<u8> {
    match value.to_le_bytes() {
        [low @ 0..=9, 0] => vec![0x0E + low],
        [low, 0] => vec![0x19, low],
        [low, high] => vec![0x1A, low, high],
    }
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The stored text of one line.
    fn text(basic: Basic, line: &str) -> Vec<u8> {
        stored_text(&lex_line(basic, line).expect("lexes"))
    }

    fn message(source: &str) -> (usize, String) {
        let e = tokenise(Basic::V1_0, source).expect_err("is refused");
        (e.line, e.message)
    }

    #[test]
    fn a_program_is_numbered_lines_then_two_zeros() {
        let program = tokenise(Basic::V1_0, "20 END\n10 PRINT \"HI\"\n").expect("tokenises");
        assert_eq!(
            program.bytes,
            b"\x0B\0\x0A\0\xBF \"HI\"\0\x06\0\x14\0\x98\0\0\0"
        );
        assert_eq!(tokenise(Basic::V1_0, "").expect("tokenises").bytes, [0, 0]);
    }

    #[test]
    fn pieces_name_their_place_in_the_source() {
        let line = lex_line(Basic::V1_0, "  10 ?\"£\";A%:x=len(b$)").expect("lexes");
        assert_eq!((line.number, line.body_column), (10, 5));
        let pieces: Vec<_> = line
            .pieces
            .iter()
            .map(|p| (p.kind, p.column, p.text.as_str()))
            .collect();
        assert_eq!(
            pieces,
            [
                (PieceKind::Keyword(0xBF), 0, "?"),
                (PieceKind::Str, 1, "\"£\""),
                (PieceKind::Punct, 5, ";"),
                (PieceKind::Name, 6, "A%"),
                (PieceKind::Punct, 8, ":"),
                (PieceKind::Name, 9, "x"),
                (PieceKind::Punct, 10, "="),
                (PieceKind::Function(0x0E), 11, "len"),
                (PieceKind::Punct, 14, "("),
                (PieceKind::Name, 15, "b$"),
                (PieceKind::Punct, 17, ")"),
            ]
        );
    }

    #[test]
    fn a_new_word_is_a_name_to_the_older_basic() {
        assert_eq!(text(Basic::V1_1, "10 FRAME"), [0xE0]);
        assert_eq!(text(Basic::V1_0, "10 FRAME"), b"\x0D\0\0FRAM\xC5");
    }

    #[test]
    fn refusals_name_the_source_line() {
        assert_eq!(message("10 CLS\nCLS").0, 2);
        assert_eq!(message("10 CLS\n\n10 CLS").0, 3);
        for number in ["0", "65536", "99999999999"] {
            let (_, message) = message(&format!("{number} CLS"));
            assert_eq!(
                message,
                format!("line number {number} out of range (1-65535)")
            );
        }
        assert!(message("10").1.contains("no text"));
        assert!(message("10 PRINT \"é\"").1.contains("'é'"));
        assert_eq!(message("10 a=1E39").1, "1E39 is too big for BASIC to hold");
        assert_eq!(
            message("10 a=&10000").1,
            "&10000 is too big for BASIC to hold"
        );
    }

    #[test]
    fn a_point_for_a_line_number_stops_only_the_newer_basic() {
        assert_eq!(text(Basic::V1_0, "10 GOTO ."), [0xA0, b' ', b'.']);
        let e = lex_line(Basic::V1_1, "10 GOTO .").expect_err("is refused");
        assert!(e.message.contains("Line too long"));
    }

    #[test]
    fn a_line_has_two_limits() {
        // What BASIC can read...
        let line = |n: usize| format!("10 REM {}", "x".repeat(n));
        assert!(tokenise(Basic::V1_0, &line(248)).is_ok());
        assert!(message(&line(249)).1.contains("256 characters"));
        // ...and what it can store: each `a+` takes five bytes.
        let line = |n: usize| format!("10 {}", "a+".repeat(n));
        assert!(tokenise(Basic::V1_0, &line(59)).is_ok());
        assert!(message(&line(60)).1.contains("300 bytes"));
    }

    #[test]
    fn a_program_too_big_for_a_cpc_is_refused() {
        let lines = |n: usize| -> String {
            (1..=n)
                .map(|i| format!("{i} REM {}\n", "x".repeat(200)))
                .collect()
        };
        // 210 lines of 207 bytes are 43,470; one more passes 43,536.
        assert!(tokenise(Basic::V1_0, &lines(210)).is_ok());
        let (line, message) = message(&lines(211));
        assert_eq!(line, 0);
        assert!(message.contains("43679 bytes"), "{message}");
    }
}
