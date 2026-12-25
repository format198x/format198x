//! MSX BASIC tokeniser and lister.
//!
//! Converts a numbered text listing into the bytes BASIC keeps in memory,
//! and lists those bytes back out the way the machine's own LIST prints them.
//! The result is the program alone: a cassette or disk container is for
//! another crate.
//!
//! The rules are the ROM's own. [`lex_line`] takes the same steps in the
//! same order as the tokeniser at `&H42B2` in MSX BASIC 1.0. It finds keywords
//! inside names, so `TOTAL` is stored as `TO` and `TAL`, as on the machine.
//!
//! # Characters
//!
//! Strings and remarks can hold the characters an MSX sold in most of Europe
//! has, such as `£`, `é`, `♥` and `█`. Machines sold in Japan, Korea and
//! Brazil show other characters for the same codes. Outside strings, remarks
//! and DATA the machine drops them without a word. This crate does the same,
//! and gives a [`Piece`] with no bytes for each one dropped.

mod chars;
mod error;
mod list;
mod number;
mod tokens;

use std::collections::BTreeMap;

pub use error::ListingError;
pub use list::{list, list_line, listed_form};
use number::Decimal;
use tokens::{
    BEFORE_LINE_NUMBERS, CALL, DATA, ELSE, FUNCTION, KEYWORDS, PRINT, REM, REMARK, SYMBOLS,
};

/// Where BASIC keeps a program, on a machine with 32 KB of memory or more.
const PROGRAM_START: usize = 0x8001;

/// The most a program can occupy: up to `&HF380`, where the machine's own
/// variables start. BASIC takes some of that too, so less fits in practice.
const LONGEST_PROGRAM: usize = 0xF380 - PROGRAM_START;

/// The most bytes a line can store, without its header or closing zero.
/// BASIC stops with `Line buffer overflow` at the next.
const LONGEST_BODY: usize = 314;

/// The longest line BASIC can read, in characters, with its number.
const LONGEST_LINE: usize = 255;

/// The highest line number.
const LAST_LINE: u16 = 65529;

/// A tokenised BASIC program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicProgram {
    /// The bytes from `&H8001`: each line as the address of the next and its
    /// number (both low byte first), its stored text and a zero, then two
    /// zeros to end the program. A machine with less memory keeps programs
    /// higher up, and puts the addresses right when it loads one.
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
    /// for REM.
    Keyword(u8),
    /// A function stored as `&HFF` and this token with its top bit set.
    Function(u8),
    /// A line number after GOTO, GOSUB, THEN and the like.
    LineNumber(u16),
    /// One letter of a name, or a digit in one. BASIC looks for a keyword at
    /// every letter, so it has no names as such.
    Name,
    /// The name after CALL or `_`, in capitals.
    Command,
    /// A decimal number, or digits stored as they are.
    Number,
    /// A hexadecimal number, `&HFF`.
    Hex,
    /// An octal number, `&O17`.
    Octal,
    /// A string literal with its quotation marks. The closing one may be
    /// missing at the end of a line.
    Str,
    /// Text stored as typed: a remark, or what follows DATA.
    Literal,
    /// One stored space.
    Space,
    /// Any other symbol, such as `:`, `(` or `<`.
    Punct,
}

/// A listing line split into its number and pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexLine {
    /// The line number, 0 to 65529.
    pub number: u16,
    /// 0-based byte offset within the source line of the text after the
    /// number, and after the one space BASIC drops there.
    pub body_column: usize,
    /// The text's pieces, in source order.
    pub pieces: Vec<Piece>,
}

/// Tokenises a text listing into the bytes BASIC stores.
///
/// Blank source lines are skipped, and every other line must start with a
/// line number. Lines are stored in number order whatever order the source
/// gives them in, as the machine stores them.
///
/// # Errors
///
/// Returns an error if a line has no number, a number out of range, a number
/// already used or no text, if it holds a character the MSX does not have or
/// a number BASIC cannot hold, if it is too long, or if the program would not
/// fit in memory.
pub fn tokenise(source: &str) -> Result<BasicProgram, ListingError> {
    let mut lines: BTreeMap<u16, Vec<u8>> = BTreeMap::new();
    for (index, raw) in source.lines().enumerate() {
        if raw.trim().is_empty() {
            continue;
        }
        let lexed = lex_line(raw).map_err(|e| ListingError::new(index + 1, e.message))?;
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
                "program is {size} bytes, more than the {LONGEST_PROGRAM} bytes an MSX has \
                 for one (&H8001-&HF37F)"
            ),
        ));
    }

    let mut bytes = Vec::with_capacity(size);
    for (number, text) in &lines {
        // Cannot truncate: the program ends below &HF380.
        let next = PROGRAM_START + bytes.len() + 5 + text.len();
        bytes.extend_from_slice(&(next as u16).to_le_bytes());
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
/// It keeps that one space on line 0. Spaces at the end of the source line
/// are dropped.
///
/// # Errors
///
/// Returns an error for a missing or out-of-range line number, a line with
/// no text (typing one deletes that line on the machine), a character the MSX
/// does not have, a number BASIC cannot hold, or a line that is too long. A
/// single line has no source context, so the error's `line` is 0;
/// [`tokenise`] and [`listed_form`] fill it in.
pub fn lex_line(line: &str) -> Result<LexLine, ListingError> {
    let fail = |message: String| Err(ListingError::new(0, message));
    let trimmed = line.trim_end();
    let text = trimmed.trim_start();
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return fail(format!("expected a line number, got: {text}"));
    }
    let Some(number) = text[..digits].parse().ok().filter(|n| *n <= LAST_LINE) else {
        return fail(format!(
            "line number {} out of range (0-{LAST_LINE})",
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
    let body = match body.strip_prefix(' ') {
        Some(rest) if number > 0 => rest,
        _ => body,
    };
    let pieces = Lexer::new(body)?.run()?;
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

/// What digits are at this point in a line (`&HF665` in the ROM's memory).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Digits {
    /// A number.
    Number,
    /// A line number: after GOTO, and on past its commas.
    LineNumber,
    /// Characters like any other: after a letter, until a symbol.
    Text,
}

/// The ROM tokeniser's state as it crosses a line.
struct Lexer<'a> {
    source: &'a str,
    /// The line as the MSX stores its characters: one byte each, or two for a
    /// picture.
    chars: Vec<Vec<u8>>,
    /// Where each of `chars` starts in `source`, and the end.
    offsets: Vec<usize>,
    pos: usize,
    digits: Digits,
    pieces: Vec<Piece>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Result<Self, ListingError> {
        let mut encoded = Vec::with_capacity(source.len());
        let mut offsets = Vec::with_capacity(source.len() + 1);
        for (offset, ch) in source.char_indices() {
            encoded.push(chars::encode(ch).ok_or_else(|| {
                ListingError::new(0, format!("{ch:?} is not a character the MSX has"))
            })?);
            offsets.push(offset);
        }
        offsets.push(source.len());
        Ok(Self {
            source,
            chars: encoded,
            offsets,
            pos: 0,
            digits: Digits::Number,
            pieces: Vec::new(),
        })
    }

    /// The first byte of the character at `at`, or zero past the end.
    fn at(&self, at: usize) -> u8 {
        self.chars.get(at).map_or(0, |bytes| bytes[0])
    }

    fn upper(&self, at: usize) -> u8 {
        self.at(at).to_ascii_uppercase()
    }

    /// The first place from `at` that is not a space.
    fn past_spaces(&self, mut at: usize) -> usize {
        while self.at(at) == b' ' {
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
        let bytes = self.chars[self.pos..end].concat();
        self.store_as(kind, end, bytes);
    }

    fn run(mut self) -> Result<Vec<Piece>, ListingError> {
        while self.pos < self.chars.len() {
            match self.at(self.pos) {
                b' ' => self.store(PieceKind::Space, self.pos + 1),
                b'"' => self.string(),
                b'&' => self.based_number()?,
                b'0'..=b'9' | b'.' => self.number()?,
                b'_' => {
                    self.digits = Digits::Number;
                    self.store(PieceKind::Punct, self.pos + 1);
                    self.command();
                }
                byte if byte.is_ascii_alphabetic() => self.word(),
                byte if byte >= 0x80 || byte == chars::PICTURE => {
                    self.store_as(PieceKind::Punct, self.pos + 1, Vec::new());
                }
                _ => self.symbol(),
            }
        }
        Ok(self.pieces)
    }

    fn string(&mut self) {
        let mut end = self.pos + 1;
        while end < self.chars.len() && self.at(end) != b'"' {
            end += 1;
        }
        self.store(PieceKind::Str, (end + 1).min(self.chars.len()));
    }

    /// The name after CALL or `_`, up to a bracket or a colon (`&H43E0`). The
    /// machine keeps its spaces and drops symbols below `0`.
    fn command(&mut self) {
        let mut end = self.pos;
        while end < self.chars.len() && !matches!(self.at(end), b'(' | b':') {
            end += 1;
        }
        if end == self.pos {
            return;
        }
        let bytes = (self.pos..end)
            .map(|at| self.upper(at))
            .filter(|byte| matches!(byte, b' ' | b'0'..=0x7F))
            .collect();
        self.store_as(PieceKind::Command, end, bytes);
    }

    /// Store everything left without looking for keywords.
    fn rest_as_typed(&mut self) {
        if self.pos < self.chars.len() {
            self.store(PieceKind::Literal, self.chars.len());
        }
    }

    /// Store what follows DATA, up to a colon outside quotation marks.
    fn data(&mut self) {
        let mut quoted = false;
        let mut end = self.pos;
        while end < self.chars.len() && (quoted || self.at(end) != b':') {
            quoted ^= self.at(end) == b'"';
            end += 1;
        }
        if end > self.pos {
            self.store(PieceKind::Literal, end);
        }
    }

    /// A keyword, or one letter of something else.
    fn word(&mut self) {
        let here = KEYWORDS.iter().find(|(word, _)| {
            (self.pos..)
                .zip(word.bytes())
                .all(|(at, b)| self.upper(at) == b)
        });
        let Some((word, token)) = here else {
            let letter = self.upper(self.pos);
            self.store_as(PieceKind::Name, self.pos + 1, vec![letter]);
            self.digits = Digits::Text;
            return;
        };
        let end = self.pos + word.len();
        if *token < 0x80 {
            let bytes = vec![FUNCTION, token | 0x80];
            self.store_as(PieceKind::Function(*token), end, bytes);
            self.digits = Digits::Number;
            return;
        }
        // ELSE is stored with a colon, so that THEN's part ends there.
        let bytes = match *token {
            ELSE => vec![b':', ELSE],
            token => vec![token],
        };
        self.store_as(PieceKind::Keyword(*token), end, bytes);
        self.digits = if BEFORE_LINE_NUMBERS.contains(token) {
            Digits::LineNumber
        } else {
            Digits::Number
        };
        match *token {
            REM => self.rest_as_typed(),
            DATA => self.data(),
            CALL => self.command(),
            _ => {}
        }
    }

    fn symbol(&mut self) {
        let byte = self.at(self.pos);
        let end = self.pos + 1;
        if byte == b'?' {
            self.store_as(PieceKind::Keyword(PRINT), end, vec![PRINT]);
            self.digits = Digits::Number;
            return;
        }
        let token = SYMBOLS
            .iter()
            .find_map(|(symbol, token)| (*symbol == byte).then_some(*token))
            .unwrap_or(byte);
        if token == REMARK {
            self.store_as(PieceKind::Keyword(token), end, vec![b':', REM, REMARK]);
            self.rest_as_typed();
            return;
        }
        self.store_as(PieceKind::Punct, end, vec![token]);
        // A list of line numbers carries on past its commas, but not past a
        // colon.
        if byte == b':' {
            self.digits = Digits::Number;
        }
        self.end_name();
    }

    /// After a symbol, digits are a number again.
    fn end_name(&mut self) {
        if self.digits == Digits::Text {
            self.digits = Digits::Number;
        }
    }

    /// Digits, by what they mean here.
    fn number(&mut self) -> Result<(), ListingError> {
        match self.digits {
            Digits::Number => self.decimal(),
            Digits::LineNumber if self.at(self.pos) != b'.' => {
                self.line_number();
                Ok(())
            }
            _ => {
                self.store(PieceKind::Number, self.pos + 1);
                Ok(())
            }
        }
    }

    /// A line number (`&H4769`). It may have spaces in it, and stops before a
    /// digit that could take it past 65529.
    fn line_number(&mut self) {
        let mut value: u16 = 0;
        let mut end = self.pos;
        loop {
            let next = self.past_spaces(end);
            let byte = self.at(next);
            if !byte.is_ascii_digit() || value > LAST_LINE / 10 {
                break;
            }
            value = value * 10 + u16::from(byte - b'0');
            end = next + 1;
        }
        let [low, high] = value.to_le_bytes();
        self.store_as(PieceKind::LineNumber(value), end, vec![0x0E, low, high]);
    }

    /// A decimal number. The ROM allows spaces anywhere inside one.
    fn decimal(&mut self) -> Result<(), ListingError> {
        let mut number = Decimal::default();
        let mut end = self.pos;
        let mut whole = false;
        loop {
            let next = self.past_spaces(end);
            match self.upper(next) {
                byte @ b'0'..=b'9' => number.digit(byte - b'0'),
                b'.' if number.point() => {}
                b'!' => {
                    number.single();
                    end = next + 1;
                    break;
                }
                b'#' => {
                    number.double();
                    end = next + 1;
                    break;
                }
                b'%' => {
                    whole = true;
                    end = next + 1;
                    break;
                }
                // The E may start ELSE or EQV.
                b'E' if matches!(self.upper(self.past_spaces(next + 1)), b'L' | b'Q') => break,
                byte @ (b'D' | b'E') => {
                    number.exponent(byte == b'D');
                    end = self.exponent(next + 1, &mut number);
                    break;
                }
                _ => break,
            }
            end = next + 1;
        }
        let Ok(bytes) = number.finish(whole) else {
            return Err(self.too_big(end));
        };
        self.store_as(PieceKind::Number, end, bytes);
        Ok(())
    }

    /// Take a sign and digits from `at`, and give back where they end.
    fn exponent(&self, at: usize, number: &mut Decimal) -> usize {
        let mut end = at;
        let sign = self.past_spaces(at);
        let negative = self.at(sign) == b'-';
        if negative || self.at(sign) == b'+' {
            end = sign + 1;
        }
        loop {
            let next = self.past_spaces(end);
            let byte = self.at(next);
            if !byte.is_ascii_digit() {
                break;
            }
            number.exponent_digit(byte - b'0');
            end = next + 1;
        }
        if negative {
            number.negate_exponent();
        }
        end
    }

    /// `&H` and hexadecimal digits, or `&O` and octal ones. Anything else
    /// leaves the `&` as a symbol: MSX BASIC reads `&B` when it runs.
    fn based_number(&mut self) -> Result<(), ListingError> {
        self.end_name();
        let letter = self.past_spaces(self.pos + 1);
        let (kind, base, token) = match self.upper(letter) {
            b'H' => (PieceKind::Hex, 16, 0x0C),
            b'O' => (PieceKind::Octal, 8, 0x0B),
            _ => {
                self.store(PieceKind::Punct, self.pos + 1);
                return Ok(());
            }
        };
        let mut end = letter + 1;
        let mut value = Some(0u16);
        while let Some(digit) = char::from(self.at(end)).to_digit(base) {
            value = value
                .and_then(|v| v.checked_mul(base as u16))
                .map(|v| v + digit as u16);
            end += 1;
        }
        let Some(value) = value else {
            return Err(self.too_big(end));
        };
        let [low, high] = value.to_le_bytes();
        self.store_as(kind, end, vec![token, low, high]);
        Ok(())
    }

    fn too_big(&self, end: usize) -> ListingError {
        let text = &self.source[self.offsets[self.pos]..self.offsets[end]];
        ListingError::new(
            0,
            format!("{text} is too big or too small for BASIC to hold"),
        )
    }
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    fn message(source: &str) -> (usize, String) {
        let e = tokenise(source).expect_err("is refused");
        (e.line, e.message)
    }

    #[test]
    fn a_program_is_linked_lines_in_number_order() {
        let program = tokenise("20 END\n\n0 CLS\n").expect("tokenises");
        assert_eq!(
            program.bytes,
            b"\x08\x80\0\0 \x9F\0\x0E\x80\x14\0\x81\0\0\0"
        );
        assert_eq!(tokenise("").expect("tokenises").bytes, [0, 0]);
    }

    #[test]
    fn pieces_name_their_place_in_the_source() {
        let line = lex_line("  10 ?\"£\";é:x=len(b$)").expect("lexes");
        assert_eq!((line.number, line.body_column), (10, 5));
        let pieces: Vec<_> = line
            .pieces
            .iter()
            .map(|p| (p.kind, p.column, p.text.as_str(), p.bytes.len()))
            .collect();
        assert_eq!(
            pieces,
            [
                (PieceKind::Keyword(0x91), 0, "?", 1),
                (PieceKind::Str, 1, "\"£\"", 3),
                (PieceKind::Punct, 5, ";", 1),
                (PieceKind::Punct, 6, "é", 0),
                (PieceKind::Punct, 8, ":", 1),
                (PieceKind::Name, 9, "x", 1),
                (PieceKind::Punct, 10, "=", 1),
                (PieceKind::Function(0x12), 11, "len", 2),
                (PieceKind::Punct, 14, "(", 1),
                (PieceKind::Name, 15, "b", 1),
                (PieceKind::Punct, 16, "$", 1),
                (PieceKind::Punct, 17, ")", 1),
            ]
        );
    }

    #[test]
    fn refusals_name_the_source_line() {
        assert_eq!(message("10 CLS\nCLS").0, 2);
        assert_eq!(message("10 CLS\n\n10 CLS").0, 3);
        for number in ["65530", "99999999999"] {
            assert_eq!(
                message(&format!("{number} CLS")).1,
                format!("line number {number} out of range (0-65529)")
            );
        }
        assert!(message("10").1.contains("no text"));
        assert!(message("10 PRINT \"€\"").1.contains("'€'"));
        for number in ["1E63", "1E-66", "&H10000", "32768%"] {
            let wanted = format!("{number} is too big or too small for BASIC to hold");
            assert_eq!(message(&format!("10 A={number}:B=1")).1, wanted);
        }
    }

    #[test]
    fn a_line_has_two_limits() {
        // What BASIC can read...
        let line = |n: usize| format!("10 REM{}", "x".repeat(n));
        assert!(tokenise(&line(249)).is_ok());
        assert!(message(&line(250)).1.contains("256 characters"));
        // ...and what it can store: each `1!` takes five bytes.
        let line = |n: usize| format!("10 {}{}", "1!".repeat(62), "A".repeat(n));
        assert!(tokenise(&line(4)).is_ok());
        assert!(message(&line(5)).1.contains("315 bytes"));
    }

    #[test]
    fn a_program_too_big_for_an_msx_is_refused() {
        let lines = |n: usize| -> String {
            (1..=n)
                .map(|i| format!("{i} REM{}\n", "x".repeat(194)))
                .collect()
        };
        // 147 lines of 200 bytes are 29,400; one more passes 29,567.
        assert!(tokenise(&lines(147)).is_ok());
        let (line, message) = message(&lines(148));
        assert_eq!(line, 0);
        assert!(message.contains("29602 bytes"), "{message}");
    }

    #[test]
    fn list_reads_what_only_a_machine_stores() {
        // An address in place of a line number, once a program has run.
        let program = b"\x09\x80\x0A\0\x89 \x0D\0\x80\0\0\0";
        assert_eq!(list(program).expect("lists"), ["10 GOTO 10"]);
        // A byte that is no token, and a number cut short.
        assert_eq!(list_line(1, &[0x80, b'A', 0x1D, 0x41]), "1 \u{FFFD}A0!");
        for cut in 0..program.len() - 1 {
            assert!(list(&program[..cut]).is_err());
        }
    }
}
