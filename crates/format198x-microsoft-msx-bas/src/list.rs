//! LIST as MSX BASIC prints a stored program (`&H5284` in the ROM): the line
//! number, a space, then the stored text with each token spelled out. It adds
//! no spaces of its own.

use crate::chars::decode;
use crate::number;
use crate::tokens::{DATA, ELSE, FUNCTION, KEYWORDS, REM, REMARK, SYMBOLS};
use crate::{ListingError, PROGRAM_START, lex_line, stored_text};

/// The most characters LIST prints after the line number. It loses any more.
const LONGEST: usize = 255;

/// One line as LIST prints it. `text` is the line's stored text, without its
/// header or closing zero.
///
/// The machine's own characters become the Unicode ones they look like. The
/// two it has no equal for, code `&HFF` and any byte that should be a token
/// but is not, become `U+FFFD`.
#[must_use]
pub fn list_line(number: u16, text: &[u8]) -> String {
    list_with(number, text, &|_| None)
}

/// `line_at` finds the number of the line at an address, for a program saved
/// after it has run: BASIC swaps the line numbers in it for addresses.
fn list_with(number: u16, text: &[u8], line_at: &dyn Fn(u16) -> Option<u16>) -> String {
    let mut out: Vec<u8> = Vec::new();
    let mut at = 0;
    let (mut quoted, mut data, mut remark) = (false, false, false);
    let word = |at: usize| {
        let byte = |at: usize| text.get(at).copied().unwrap_or(0);
        u16::from_le_bytes([byte(at), byte(at + 1)])
    };
    while let Some(&byte) = text.get(at) {
        let mut size = 1;
        match byte {
            0 => break,
            // The ROM looks for numbers before it looks for quotation marks.
            0x0B => {
                out.extend(format!("&O{:o}", word(at + 1)).bytes());
                size = 3;
            }
            0x0C => {
                out.extend(format!("&H{:X}", word(at + 1)).bytes());
                size = 3;
            }
            0x0D => {
                let address = word(at + 1);
                let number = line_at(address).unwrap_or(address);
                out.extend(number.to_string().bytes());
                size = 3;
            }
            0x0E => {
                out.extend(word(at + 1).to_string().bytes());
                size = 3;
            }
            0x0F => {
                let value = text.get(at + 1).copied().unwrap_or(0);
                out.extend(value.to_string().bytes());
                size = 2;
            }
            0x11..=0x1A => out.extend((byte - 0x11).to_string().bytes()),
            0x1C => {
                out.extend((word(at + 1) as i16).to_string().bytes());
                size = 3;
            }
            0x1D | 0x1F => {
                size = if byte == 0x1D { 5 } else { 9 };
                let mut real = text[at + 1..text.len().min(at + size)].to_vec();
                real.resize(size - 1, 0);
                out.extend(number::listed(&real).bytes());
            }
            0x80.. if quoted || data => out.push(byte),
            // The apostrophe is stored as `:REM'`.
            REMARK if remark && out.ends_with(b":REM") => {
                out.truncate(out.len() - 4);
                out.push(b'\'');
            }
            0x80.. if remark => out.push(byte),
            0x80.. => {
                data = byte == DATA;
                remark = byte == REM;
                let mut token = byte;
                if byte == FUNCTION {
                    token = text.get(at + 1).copied().unwrap_or(0) & 0x7F;
                    size = 2;
                }
                // ELSE is stored with a colon in front of it.
                if token == ELSE {
                    out.pop();
                }
                match spelling(token) {
                    Some(word) => out.extend(word),
                    None => out.push(0xFF),
                }
            }
            _ => {
                quoted ^= byte == b'"';
                data &= byte != b':' || quoted;
                out.push(byte);
            }
        }
        at += size;
    }
    out.truncate(LONGEST);
    format!("{number} {}", decode(&out))
}

fn spelling(token: u8) -> Option<Vec<u8>> {
    let keyword = KEYWORDS.iter().find(|(_, t)| *t == token);
    let symbol = SYMBOLS.iter().find(|(_, t)| *t == token);
    keyword
        .map(|(word, _)| word.as_bytes().to_vec())
        .or_else(|| symbol.map(|(symbol, _)| vec![*symbol]))
}

/// Every line of a stored program, as LIST prints them. Bytes after the end
/// marker are ignored, as the machine ignores them.
///
/// The links between lines are addresses in the machine that stored them, so
/// they are not followed: each line is read to its end.
///
/// # Errors
///
/// Returns an error if a line runs past the end, or if the program has no
/// end marker. It reads bytes, not source text, so the error's `line` is 0.
pub fn list(program: &[u8]) -> Result<Vec<String>, ListingError> {
    let bad = |what: &str| ListingError::new(0, format!("bad program: {what}"));
    let word = |at: usize| {
        let bytes = program.get(at..at.checked_add(2)?)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    };
    // An address points at the zero before the line.
    let line_at = |address: u16| {
        let line = usize::from(address).checked_sub(PROGRAM_START - 1)?;
        word(line + 2)
    };
    let mut lines = Vec::new();
    let mut at = 0;
    while word(at).ok_or_else(|| bad("it has no end marker"))? != 0 {
        let number = word(at + 2).ok_or_else(|| bad("a line runs past the end"))?;
        let text = &program[at + 4..];
        let length = text_length(text).ok_or_else(|| bad("a line runs past the end"))?;
        lines.push(list_with(number, &text[..length], &line_at));
        at += 4 + length + 1;
    }
    Ok(lines)
}

/// Where a line's text ends (`&H4260`): the first zero that is not part of a
/// number. The ROM looks for numbers in strings and remarks too.
fn text_length(text: &[u8]) -> Option<usize> {
    let mut at = 0;
    loop {
        at += match text.get(at)? {
            0 => return Some(at),
            0x0B..=0x0E | 0x1C => 3,
            0x0F => 2,
            0x1D => 5,
            0x1F => 9,
            _ => 1,
        };
    }
}

/// The lines LIST would print for a text listing, in source order, each with
/// its 0-based source line. Blank source lines are skipped.
///
/// # Errors
///
/// Returns an error under the same conditions as [`lex_line`].
pub fn listed_form(source: &str) -> Result<Vec<(usize, String)>, ListingError> {
    source
        .lines()
        .enumerate()
        .filter(|(_, raw)| !raw.trim().is_empty())
        .map(|(index, raw)| {
            let line = lex_line(raw).map_err(|e| ListingError::new(index + 1, e.message))?;
            Ok((index, list_line(line.number, &stored_text(&line))))
        })
        .collect()
}
