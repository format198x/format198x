//! BBC BASIC II tokeniser and lister, for the BBC Micro Model B.
//!
//! Converts a numbered text listing into the bytes BASIC II keeps in memory,
//! and lists those bytes back out the way the machine's own LIST prints them.
//! The result is the program alone, as `SAVE` writes it: a cassette or disc
//! container is for another crate.
//!
//! The rules are the ROM's. Its tokeniser is the routine at `&8951` in
//! BASIC II, and [`lex_line`] takes the same steps in the same order, so
//! keyword abbreviations (`P.`), names that hide a keyword (`TIMER`), star
//! commands (`*FX 19`) and line numbers after GOTO are stored as the machine
//! stores them.
//!
//! # The pound sign
//!
//! The BBC Micro keeps `£` at code `&60`, where ASCII has a backtick. A
//! listing may use either; LIST, and so this crate, shows `£`.

mod error;
mod list;
mod tokens;

use std::collections::BTreeMap;

pub use error::ListingError;
pub use list::{list, list_line, listed_form};
use tokens::{CONDITIONAL, KEYWORDS, LINE_NUMBER, LITERAL, MIDDLE, NAME, PSEUDO_VARIABLE, START};

/// The token that introduces a stored line number: this byte, then three
/// bytes holding the number.
const LINE_NUMBER_TOKEN: u8 = 0x8D;

/// The highest line number BASIC II accepts. It stores a number's top bit
/// set to mark the end of the program, so 15 bits are left.
const LAST_LINE: u16 = 32_767;

/// The longest line text BASIC II can store: one byte holds the whole line's
/// length, and the number, the length and the closing return take four.
const LONGEST_TEXT: usize = 255 - 4;

/// The most a program can occupy: from `PAGE` at `&E00`, where a Model B
/// without a disc system starts it, to the MODE 7 screen at `&7C00`. Every
/// other mode, and every variable, leaves it less.
const LONGEST_PROGRAM: usize = 0x7C00 - 0x0E00;

/// A tokenised BASIC program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicProgram {
    /// The bytes from `PAGE` up to `TOP`: each line as a return, its number
    /// (high byte first), its length and its text, then `&0D &FF`.
    pub bytes: Vec<u8>,
}

/// One stored piece of a line's text, with where it came from in the source.
///
/// Concatenating the `bytes` of a line's pieces gives the stored text,
/// without the line's header or closing return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// What sort of text this piece is.
    pub kind: PieceKind,
    /// The bytes this piece stores.
    pub bytes: Vec<u8>,
    /// 0-based byte offset of the piece within the line's text, which starts
    /// straight after the line number. Add [`LexLine::body_column`] for the
    /// offset in the source line.
    pub column: usize,
    /// The source text the piece came from, as typed.
    pub text: String,
}

/// What sort of text a [`Piece`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PieceKind {
    /// A keyword stored as this token. Its text may be an abbreviation,
    /// such as `P.`.
    Keyword(u8),
    /// A line number after GOTO, GOSUB, THEN and the like, stored as four
    /// bytes whatever its size.
    LineNumber(u16),
    /// A variable name, with any `%` or `$` that ends it, or the name of a
    /// FN or PROC.
    Name,
    /// A run of digits and points. An exponent is not part of it: BASIC II
    /// reads the `E5` of `1E5` as a name at this stage.
    Number,
    /// `&` and the hexadecimal digits after it.
    Hex,
    /// A string literal with its quotation marks. The closing one may be
    /// missing at the end of a line.
    Str,
    /// Text stored as typed to the end of the line: what follows REM or
    /// DATA, or a star command with its `*`.
    Literal,
    /// One stored space.
    Space,
    /// Any other single character, such as `:` or `(`.
    Punct,
}

/// A listing line split into its number and pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexLine {
    /// The line number, 0 to 32767.
    pub number: u16,
    /// 0-based byte offset within the source line of the text after the
    /// number.
    pub body_column: usize,
    /// The text's pieces, in source order.
    pub pieces: Vec<Piece>,
}

/// Tokenises a text listing into the bytes BASIC II stores.
///
/// Blank source lines are skipped, and every other line must start with a
/// line number. Lines are stored in number order whatever order the source
/// gives them in, as the machine stores them.
///
/// # Errors
///
/// Returns an error if a line has no number, a number out of range, a number
/// already used or no text, if it holds a character the BBC Micro's keyboard
/// does not give, if its text is too long to store, or if the program would
/// not fit in a Model B.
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

    let size = 2 + lines.values().map(|text| 4 + text.len()).sum::<usize>();
    if size > LONGEST_PROGRAM {
        return Err(ListingError::new(
            0,
            format!(
                "program is {size} bytes, more than the {LONGEST_PROGRAM} bytes a Model B \
                 has for one (&0E00-&7BFF, in MODE 7)"
            ),
        ));
    }

    let mut bytes = Vec::with_capacity(size);
    for (number, text) in &lines {
        bytes.push(b'\r');
        bytes.extend_from_slice(&number.to_be_bytes());
        // Cannot truncate: lex_line refuses text over LONGEST_TEXT.
        bytes.push((4 + text.len()) as u8);
        bytes.extend_from_slice(text);
    }
    bytes.extend_from_slice(&[b'\r', 0xFF]);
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
/// BASIC II stores every space after the line number, so the pieces start
/// with a [`PieceKind::Space`] when the listing has one there. Spaces at the
/// end of the source line are dropped.
///
/// # Errors
///
/// Returns an error for a missing or out-of-range line number, a line with
/// no text (typing one deletes that line on the machine), a character with
/// no BBC Micro equivalent, or text too long to store. A single line has no
/// source context, so the error's `line` is 0; [`tokenise`] and
/// [`listed_form`] fill it in.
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
    let pieces = Lexer::new(body)?.run();
    let stored: usize = pieces.iter().map(|p| p.bytes.len()).sum();
    if stored > LONGEST_TEXT {
        return fail(format!(
            "line {number} stores {stored} bytes of text, more than the {LONGEST_TEXT} \
             BASIC II allows"
        ));
    }
    Ok(LexLine {
        number,
        body_column: trimmed.len() - text.len() + digits,
        pieces,
    })
}

/// Whether BASIC II counts a character as part of a name (`&8926`): digits,
/// letters, `_` and `£`.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'`'
}

/// The ROM tokeniser's state as it crosses a line.
struct Lexer<'a> {
    source: &'a str,
    /// The line in the BBC Micro's character codes.
    bytes: Vec<u8>,
    /// Where each of `bytes` starts in `source`, and the end.
    offsets: Vec<usize>,
    pos: usize,
    /// Whether a statement starts here (`&3B` is zero in the ROM).
    at_start: bool,
    /// Whether digits are a line number here (`&3C` is non-zero).
    line_numbers: bool,
    pieces: Vec<Piece>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Result<Self, ListingError> {
        let mut bytes = Vec::with_capacity(source.len());
        let mut offsets = Vec::with_capacity(source.len() + 1);
        for (offset, ch) in source.char_indices() {
            bytes.push(match ch {
                '£' => b'`',
                ' '..='~' => ch as u8,
                _ => {
                    return Err(ListingError::new(
                        0,
                        format!("{ch:?} is not a character the BBC Micro's keyboard gives"),
                    ));
                }
            });
            offsets.push(offset);
        }
        offsets.push(source.len());
        Ok(Self {
            source,
            bytes,
            offsets,
            pos: 0,
            at_start: true,
            // The ROM turns line numbers on for the number that starts the
            // line, and nothing turns them off until a statement begins. So
            // digits typed straight after it are stored as one too.
            line_numbers: true,
            pieces: Vec::new(),
        })
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.pos + ahead).copied()
    }

    /// How many characters from `from` satisfy `test`.
    fn run_length(&self, from: usize, test: impl Fn(u8) -> bool) -> usize {
        self.bytes
            .iter()
            .skip(self.pos + from)
            .take_while(|b| test(**b))
            .count()
    }

    /// Store `length` characters as they are.
    fn store(&mut self, kind: PieceKind, length: usize) {
        let bytes = self.bytes[self.pos..self.pos + length].to_vec();
        self.store_as(kind, length, bytes);
    }

    /// Store `length` characters as `bytes`.
    fn store_as(&mut self, kind: PieceKind, length: usize, bytes: Vec<u8>) {
        let (start, end) = (self.offsets[self.pos], self.offsets[self.pos + length]);
        self.pieces.push(Piece {
            kind,
            bytes,
            column: start,
            text: self.source[start..end].to_owned(),
        });
        self.pos += length;
    }

    /// The statement is under way: `*` multiplies and digits are a number.
    fn mid_statement(&mut self) {
        self.at_start = false;
        self.line_numbers = false;
    }

    fn run(mut self) -> Vec<Piece> {
        while let Some(byte) = self.peek(0) {
            match byte {
                b' ' => self.store(PieceKind::Space, 1),
                b'&' => {
                    let digits = self.run_length(1, |b| matches!(b, b'0'..=b'9' | b'A'..=b'F'));
                    self.store(PieceKind::Hex, 1 + digits);
                }
                b'"' => {
                    let inside = self.run_length(1, |b| b != b'"');
                    let closed = usize::from(self.peek(1 + inside).is_some());
                    self.store(PieceKind::Str, 1 + inside + closed);
                }
                b':' => {
                    self.store(PieceKind::Punct, 1);
                    self.at_start = true;
                    self.line_numbers = false;
                }
                // A list of line numbers carries on past its commas.
                b',' => self.store(PieceKind::Punct, 1),
                b'*' if self.at_start => self.rest_as_typed(),
                b'0'..=b'9' | b'.' => self.number(),
                _ if is_name_byte(byte) => self.word(),
                _ => {
                    self.store(PieceKind::Punct, 1);
                    self.mid_statement();
                }
            }
        }
        self.pieces
    }

    /// Store everything left without looking for keywords.
    fn rest_as_typed(&mut self) {
        let length = self.bytes.len() - self.pos;
        if length > 0 {
            self.store(PieceKind::Literal, length);
        }
    }

    fn number(&mut self) {
        if self.line_numbers {
            let digits = self.run_length(0, |b| b.is_ascii_digit());
            let number = self.source[self.offsets[self.pos]..self.offsets[self.pos + digits]]
                .parse()
                .ok()
                .filter(|n| *n <= LAST_LINE);
            if let Some(number) = number {
                self.store_as(
                    PieceKind::LineNumber(number),
                    digits,
                    encode_line_number(number).to_vec(),
                );
                return;
            }
        }
        let length = self.run_length(0, |b| b.is_ascii_digit() || b == b'.');
        self.store(PieceKind::Number, length);
        self.mid_statement();
    }

    fn word(&mut self) {
        let Some((token, flags, length)) = self.keyword() else {
            let mut length = self.run_length(0, is_name_byte);
            length += usize::from(matches!(self.peek(length), Some(b'%' | b'$')));
            self.store(PieceKind::Name, length);
            self.mid_statement();
            return;
        };
        let token = if flags & PSEUDO_VARIABLE != 0 && self.at_start {
            token + 0x40
        } else {
            token
        };
        self.store_as(PieceKind::Keyword(token), length, vec![token]);
        // The ROM acts on the flags from the lowest bit up, so a later one
        // wins: TRACE is both MIDDLE and LINE_NUMBER.
        if flags & MIDDLE != 0 {
            self.mid_statement();
        }
        if flags & START != 0 {
            self.at_start = true;
            self.line_numbers = false;
        }
        if flags & NAME != 0 {
            let name = self.run_length(0, is_name_byte);
            if name > 0 {
                self.store(PieceKind::Name, name);
            }
        }
        if flags & LINE_NUMBER != 0 {
            self.line_numbers = true;
        }
        if flags & LITERAL != 0 {
            self.rest_as_typed();
        }
    }

    /// The keyword here: its token, its flags and how many characters it
    /// takes, counting an abbreviation's point. The ROM takes the first
    /// entry that fits, then gives up on the whole word if that entry needs
    /// a name to end and it doesn't.
    fn keyword(&self) -> Option<(u8, u8, usize)> {
        let (entry, length) = KEYWORDS.iter().find_map(|entry| {
            let text = entry.text.as_bytes();
            let same = text
                .iter()
                .enumerate()
                .take_while(|&(i, b)| self.peek(i) == Some(*b))
                .count();
            if same == text.len() {
                Some((entry, same))
            } else if same > 0 && self.peek(same) == Some(b'.') {
                Some((entry, same + 1))
            } else {
                None
            }
        })?;
        if entry.flags & CONDITIONAL != 0 && self.peek(length).is_some_and(is_name_byte) {
            return None;
        }
        Some((entry.token, entry.flags, length))
    }
}

/// A line number as BASIC II stores it inside a line. Each byte is kept
/// between `&40` and `&7F`, so none can be taken for a token or a return
/// (*The BASIC ROM User Guide*, section 2.3.2).
fn encode_line_number(number: u16) -> [u8; 4] {
    let [high, low] = number.to_be_bytes();
    [
        LINE_NUMBER_TOKEN,
        (((low & 0xC0) >> 2) | ((high & 0xC0) >> 4)) ^ 0x54,
        (low & 0x3F) | 0x40,
        (high & 0x3F) | 0x40,
    ]
}

/// The number three stored bytes hold, the inverse of
/// [`encode_line_number`]. LIST reads them this way (`&97EB`).
pub(crate) fn decode_line_number([top, low, high]: [u8; 3]) -> u16 {
    u16::from_be_bytes([(top << 4) ^ high, ((top << 2) & 0xC0) ^ low])
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The stored text of one line.
    fn text(line: &str) -> Vec<u8> {
        stored_text(&lex_line(line).expect("lexes"))
    }

    fn message(source: &str) -> (usize, String) {
        let e = tokenise(source).expect_err("is refused");
        (e.line, e.message)
    }

    #[test]
    fn a_program_is_numbered_lines_then_an_end_marker() {
        let program = tokenise("20 END\n10 PRINT \"HI\"\n").expect("tokenises");
        assert_eq!(
            program.bytes,
            b"\r\x00\x0A\x0B \xF1 \"HI\"\r\x00\x14\x06 \xE0\r\xFF"
        );
        assert_eq!(tokenise("").expect("tokenises").bytes, b"\r\xFF");
    }

    #[test]
    fn line_numbers_survive_their_stored_form() {
        for number in 0..=LAST_LINE {
            let [token, a, b, c] = encode_line_number(number);
            assert_eq!(token, LINE_NUMBER_TOKEN);
            assert!([a, b, c].iter().all(|b| (0x40..0x80).contains(b)));
            assert_eq!(decode_line_number([a, b, c]), number);
        }
    }

    #[test]
    fn pieces_name_their_place_in_the_source() {
        let line = lex_line("  10 P.\"£\";A%").expect("lexes");
        assert_eq!((line.number, line.body_column), (10, 4));
        let pieces: Vec<_> = line
            .pieces
            .iter()
            .map(|p| (p.kind, p.column, p.text.as_str()))
            .collect();
        assert_eq!(
            pieces,
            [
                (PieceKind::Space, 0, " "),
                (PieceKind::Keyword(0xF1), 1, "P."),
                (PieceKind::Str, 3, "\"£\""),
                (PieceKind::Punct, 7, ";"),
                (PieceKind::Name, 8, "A%"),
            ]
        );
    }

    #[test]
    fn pound_and_backtick_are_the_same_character() {
        assert_eq!(text("10 PRINT \"£\""), text("10 PRINT \"`\""));
    }

    #[test]
    fn refusals_name_the_source_line() {
        assert_eq!(message("10 CLS\nCLS").0, 2);
        assert_eq!(message("10 CLS\n\n10 CLS").0, 3);
        assert_eq!(
            message("32768 CLS").1,
            "line number 32768 out of range (0-32767)"
        );
        assert!(message("99999999999 CLS").1.contains("out of range"));
        assert!(message("10").1.contains("no text"));
        assert!(message("10 PRINT \"é\"").1.contains("'é'"));
        assert!(message("10 A\tB").1.contains("'\\t'"));
    }

    #[test]
    fn a_line_holds_251_bytes_of_text_and_no_more() {
        let line = |n: usize| format!("10{}", "A".repeat(n));
        let stored = tokenise(&line(LONGEST_TEXT)).expect("fits").bytes;
        assert_eq!(stored[3], 255);
        assert!(message(&line(LONGEST_TEXT + 1)).1.contains("252 bytes"));
    }

    #[test]
    fn a_program_too_big_for_a_model_b_is_refused() {
        // 110 lines of 255 bytes are 28,050; one more line passes 28,160.
        let lines = |n: usize| -> String {
            (1..=n)
                .map(|i| format!("{i}{}\n", "A".repeat(LONGEST_TEXT)))
                .collect()
        };
        assert_eq!(tokenise(&lines(110)).expect("fits").bytes.len(), 28_052);
        let (line, message) = message(&lines(111));
        assert_eq!(line, 0);
        assert!(message.contains("28307 bytes"), "{message}");
    }
}
