//! LIST as BASIC II prints a stored program (`&B5A9` to `&B68B` in the ROM,
//! with the default `LISTO 0`): the line number in a field of five, then the
//! stored text with each token outside quotation marks spelled out.

use crate::tokens::keyword_text;
use crate::{LINE_NUMBER_TOKEN, ListingError, decode_line_number, lex_line, stored_text};

/// One line as LIST prints it. `text` is the line's stored text, without its
/// header or closing return.
///
/// The result is text, not a picture of the screen: code `&60` is `£`, and a
/// byte that is neither a token nor a printable character becomes the Unicode
/// character with the same code.
#[must_use]
pub fn list_line(number: u16, text: &[u8]) -> String {
    let mut out = format!("{number:>5}");
    let mut quoted = false;
    let mut rest = text;
    while let [byte, after @ ..] = rest {
        rest = after;
        if *byte == b'"' {
            quoted = !quoted;
        }
        match (*byte, after) {
            (LINE_NUMBER_TOKEN, [a, b, c, after @ ..]) if !quoted => {
                out.push_str(&decode_line_number([*a, *b, *c]).to_string());
                rest = after;
            }
            (b'`', _) => out.push('£'),
            (byte, _) => match keyword_text(byte).filter(|_| !quoted) {
                Some(keyword) => out.push_str(keyword),
                None => out.push(char::from(byte)),
            },
        }
    }
    out
}

/// Every line of a stored program, as LIST prints them. Bytes after the end
/// marker are ignored, as the machine ignores them.
///
/// # Errors
///
/// Returns an error where the machine would report `Bad program`: a line
/// that does not start with a return, or whose length does not reach the
/// next one. It reads bytes, not source text, so the error's `line` is 0.
pub fn list(program: &[u8]) -> Result<Vec<String>, ListingError> {
    let bad = |what: &str| ListingError::new(0, format!("bad program: {what}"));
    let mut lines = Vec::new();
    let mut rest = program;
    loop {
        match rest {
            [b'\r', high, ..] if *high >= 0x80 => return Ok(lines),
            [b'\r', high, low, length, ..] => {
                let text = rest
                    .get(4..usize::from(*length))
                    .ok_or_else(|| bad("a line runs past the end"))?;
                lines.push(list_line(u16::from_be_bytes([*high, *low]), text));
                rest = &rest[usize::from(*length)..];
            }
            [b'\r', ..] => return Err(bad("it ends inside a line's header")),
            [] => return Err(bad("it has no end marker")),
            _ => return Err(bad("a line does not start where the last one ends")),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenise;

    #[test]
    fn a_listing_lists_as_it_was_written() {
        let source = "   10 REM Fairway\n  100 DEF PROCshot(a)\n32767 GOTO 10";
        let program = tokenise(source).expect("tokenises");
        assert_eq!(list(&program.bytes).expect("lists").join("\n"), source);
    }

    #[test]
    fn abbreviations_list_in_full() {
        let listed = listed_form("\n10P.\"P.\":G.10").expect("lists");
        assert_eq!(listed, [(1, "   10PRINT\"P.\":GOTO10".to_owned())]);
    }

    #[test]
    fn a_damaged_program_is_an_error() {
        for (bytes, why) in [
            (&b""[..], "no end marker"),
            (b"\r", "inside a line's header"),
            (b"\r\x00\x0A", "inside a line's header"),
            (b"\r\x00\x0A\x09 \xF1", "past the end"),
            (b"\r\x00\x0A\x03\xE0\r\xFF", "past the end"),
            (b"\r\x00\x0A\x05\xE0X\r\xFF", "where the last one ends"),
            (b"A\r\xFF", "where the last one ends"),
        ] {
            let e = list(bytes).expect_err("is refused");
            assert!(e.message.contains(why), "{bytes:?}: {e}");
        }
        assert!(list(b"\r\xFFanything").expect("lists").is_empty());
    }

    #[test]
    fn a_line_number_cut_short_is_shown_as_its_bytes() {
        assert_eq!(list_line(10, &[0x8D, 0x54]), "   10\u{8D}T");
    }
}
