//! LIST as Locomotive BASIC prints a stored program (`&E254` in BASIC 1.1,
//! `&E163` in 1.0): the line number, a space, then the stored text with each
//! token spelled out. A space goes between two words that would otherwise
//! run together.

use crate::{
    Basic, COLON, ELSE, FN, FUNCTION, ListingError, PROGRAM_START, REM, REMARK, is_name_byte,
    lex_line, real, stored_text,
};

/// The most characters LIST can print for one line. It loses any more.
const LONGEST: usize = 255;

/// One line as LIST prints it. `text` is the line's stored text, without its
/// header or closing zero.
///
/// The result is text, not a picture of the screen: code `&A3` is `£`, and
/// any other byte that is not a printable character becomes the Unicode
/// character with the same code. A byte that should be a token, but is not
/// one this version knows, is shown the same way; the machine stops with
/// `Syntax error`.
///
/// BASIC 1.0 lists remarks like the rest of the line, so a pound sign in one
/// comes out as a keyword, `INPUT`. So it does here.
#[must_use]
pub fn list_line(basic: Basic, number: u16, text: &[u8]) -> String {
    list_with(basic, number, text, &|_| None)
}

/// `line_at` finds the number of the line at an address, for a program saved
/// after it has run: BASIC swaps the line numbers in it for addresses.
fn list_with(
    basic: Basic,
    number: u16,
    text: &[u8],
    line_at: &dyn Fn(u16) -> Option<u16>,
) -> String {
    let mut lister = Lister {
        basic,
        text,
        pos: 0,
        out: Vec::new(),
        word: false,
    };
    lister.put_all(&number.to_string());
    lister.put(b' ');
    while lister.pos < text.len() && lister.at(0) != 0 {
        lister.step(line_at);
    }
    lister.out.into_iter().map(char::from).collect()
}

struct Lister<'a> {
    basic: Basic,
    text: &'a [u8],
    pos: usize,
    out: Vec<u8>,
    /// Whether the last thing printed was a word, so that another needs a
    /// space before it.
    word: bool,
}

impl Lister<'_> {
    fn at(&self, ahead: usize) -> u8 {
        self.text.get(self.pos + ahead).copied().unwrap_or(0)
    }

    fn put(&mut self, byte: u8) {
        if self.out.len() < LONGEST {
            self.out.push(byte);
        }
    }

    fn put_all(&mut self, text: &str) {
        text.bytes().for_each(|b| self.put(b));
    }

    fn space_between_words(&mut self) {
        if self.word {
            self.put(b' ');
        }
    }

    fn step(&mut self, line_at: &dyn Fn(u16) -> Option<u16>) {
        let byte = self.at(0);
        // BASIC 1.0 takes types 5 to 10 as characters, and 1.1 as names.
        // Neither stores one.
        let first_character = if self.basic == Basic::V1_0 { 5 } else { 0x0E };
        match byte {
            0x80.. => self.keyword(),
            COLON => match self.at(1) {
                ELSE | REMARK => {
                    self.pos += 1;
                    self.keyword();
                }
                _ => self.character(b':'),
            },
            _ if byte < first_character || matches!(byte, 0x0B..=0x0D) => self.name(),
            0x0E..=0x1F => self.number(line_at),
            b'|' => self.command(),
            b'"' => self.string(),
            _ => {
                let part_of_a_word = matches!(byte, b'!' | b'$' | b'%')
                    || (self.basic == Basic::V1_1 && is_name_byte(byte));
                if part_of_a_word {
                    self.space_between_words();
                }
                self.character(byte);
            }
        }
    }

    fn character(&mut self, byte: u8) {
        self.put(byte);
        self.pos += 1;
        self.word = false;
    }

    fn string(&mut self) {
        self.character(b'"');
        while self.at(0) != 0 {
            let byte = self.at(0);
            self.character(byte);
            if byte == b'"' {
                return;
            }
        }
    }

    /// Print a name up to its marked last letter.
    fn letters(&mut self) {
        while self.pos < self.text.len() {
            let byte = self.at(0);
            self.put(byte & 0x7F);
            self.pos += 1;
            if byte & 0x80 != 0 {
                return;
            }
        }
    }

    fn name(&mut self) {
        self.space_between_words();
        let kind = self.at(0);
        self.pos += 3;
        self.letters();
        self.word = kind >= 0x0B;
        if !self.word {
            self.put((kind ^ 0x27) & 0xFD);
        }
    }

    fn command(&mut self) {
        self.word = true;
        self.put(b'|');
        let ends_here = self.at(1) != 0;
        self.pos += 2;
        if !ends_here {
            self.letters();
        }
    }

    fn keyword(&mut self) {
        let first = self.at(0);
        self.pos += 1;
        let token = if first == FUNCTION {
            self.pos += 1;
            self.text.get(self.pos - 1).copied().unwrap_or(0)
        } else {
            first
        };
        let words = self.basic.keywords().map(|k| (k.text, k.token));
        let symbols = self.basic.symbols().iter().copied();
        let Some((text, _)) = words.chain(symbols).find(|(_, t)| *t == token) else {
            self.put(token);
            self.word = false;
            return;
        };
        let is_word = text.starts_with(|c: char| c.is_ascii_alphabetic());
        if is_word {
            self.space_between_words();
        }
        for byte in text.bytes().filter(|b| *b != b'~') {
            self.put(byte);
        }
        self.word = text.bytes().last().is_some_and(is_name_byte) && token != FN;
        // BASIC 1.1 prints a remark as it stands.
        if self.basic == Basic::V1_1 && matches!(first, REM | REMARK) {
            while self.at(0) != 0 {
                self.put(self.at(0));
                self.pos += 1;
            }
        }
    }

    fn number(&mut self, line_at: &dyn Fn(u16) -> Option<u16>) {
        self.space_between_words();
        let token = self.at(0);
        let value = u16::from_le_bytes([self.at(1), self.at(2)]);
        let (length, text) = match token {
            0x1B => (3, format!("&X{value:b}")),
            0x1C => (3, format!("&{value:X}")),
            0x1D => (3, line_at(value).unwrap_or(value).to_string()),
            0x1E => (3, value.to_string()),
            0x1A => (3, value.cast_signed().to_string()),
            0x1F => {
                let stored = [1, 2, 3, 4, 5].map(|ahead| self.at(ahead));
                (6, real::print(stored))
            }
            0x19 => (2, self.at(1).to_string()),
            _ => (1, (token - 0x0E).to_string()),
        };
        self.put_all(&text);
        self.pos += length;
        self.word = true;
    }
}

/// Every line of a stored program, as LIST prints them. Bytes after the end
/// marker are ignored, as the machine ignores them.
///
/// # Errors
///
/// Returns an error if a line's length does not reach the next one, or if
/// the program has no end marker. It reads bytes, not source text, so the
/// error's `line` is 0.
pub fn list(basic: Basic, program: &[u8]) -> Result<Vec<String>, ListingError> {
    let bad = |what: &str| ListingError::new(0, format!("bad program: {what}"));
    let word = |at: usize| {
        let bytes = program.get(at..at + 2)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    };
    // An address points just before the line.
    let line_at = |address: u16| {
        let line = usize::from(address).checked_sub(PROGRAM_START - 1)?;
        word(line + 2)
    };
    let mut lines = Vec::new();
    let mut at = 0;
    loop {
        let length = usize::from(word(at).ok_or_else(|| bad("it has no end marker"))?);
        if length == 0 {
            return Ok(lines);
        }
        if length < 5 {
            return Err(bad("a line is too short to hold its own number"));
        }
        let text = program
            .get(at + 4..at + length)
            .ok_or_else(|| bad("a line runs past the end"))?;
        let number = word(at + 2).unwrap_or(0);
        lines.push(list_with(basic, number, text, &line_at));
        at += length;
    }
}

/// The lines LIST would print for a text listing, in source order, each with
/// its 0-based source line. Blank source lines are skipped.
///
/// # Errors
///
/// Returns an error under the same conditions as [`lex_line`].
pub fn listed_form(basic: Basic, source: &str) -> Result<Vec<(usize, String)>, ListingError> {
    source
        .lines()
        .enumerate()
        .filter(|(_, raw)| !raw.trim().is_empty())
        .map(|(index, raw)| {
            let line = lex_line(basic, raw).map_err(|e| ListingError::new(index + 1, e.message))?;
            Ok((index, list_line(basic, line.number, &stored_text(&line))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_program_is_an_error() {
        for (bytes, why) in [
            (&b""[..], "no end marker"),
            (b"\x06", "no end marker"),
            (b"\x04\0\x0A\0", "too short"),
            (b"\x09\0\x0A\0\x98\0\0\0", "past the end"),
            (b"\x06\0\x0A\0\x98\0", "no end marker"),
        ] {
            let e = list(Basic::V1_1, bytes).expect_err("is refused");
            assert!(e.message.contains(why), "{bytes:?}: {e}");
        }
        assert!(
            list(Basic::V1_1, b"\0\0anything")
                .expect("lists")
                .is_empty()
        );
    }

    #[test]
    fn an_address_lists_as_the_line_it_points_to() {
        // `20 GOTO 10` once it has run: the address is one before the line's,
        // and the first line is at &0170.
        let program = b"\x06\0\x0A\0\x8A\0\x0A\0\x14\0\xA0 \x1D\x6F\x01\0\0\0";
        assert_eq!(
            list(Basic::V1_0, program).expect("lists"),
            ["10 CLS", "20 GOTO 10"]
        );
    }

    #[test]
    fn a_line_cut_short_or_unknown_lists_without_panicking() {
        for byte in 0..=255 {
            for basic in [Basic::V1_0, Basic::V1_1] {
                let _ = list_line(basic, 10, &[byte]);
                let _ = list_line(basic, 10, &[0xFF, byte]);
                let _ = list_line(basic, 10, &[0x1F, byte, byte, byte, byte, byte]);
            }
        }
    }

    #[test]
    fn a_long_line_loses_its_end() {
        let listed = list_line(Basic::V1_1, 10, &[0xBF; 60]);
        assert_eq!(listed.len(), 255);
        assert!(listed.ends_with("PRINT "));
    }
}
