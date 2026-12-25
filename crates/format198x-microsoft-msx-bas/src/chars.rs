//! The MSX's characters, as sold outside Japan, Korea and Brazil.
//!
//! The pictures are the ones a Toshiba HX-10's ROM draws. Codes 1 to 31 are
//! controls when printed, so the machine writes those pictures as two bytes:
//! 1, then the code plus 64.

/// Codes 1 to 31, each written after a 1.
const LOW: &str = "☺☻♥♦♣♠•◘○◙♂♀♪♫☼╂┴┬┤├┼│─┌┐└┘╳╱╲┿";

/// Codes 128 to 254.
const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»\
                    ÃãĨĩÕõŨũĲĳ¾∽◇‰¶§▂▚▆🮂▬🮅▎▞▊🮇🮊🮙🮘🭭🭯🭬🭮🮚🮛▘▗▝▖🮖Δ‡ω█▄▌▐▀\
                    αßΓπΣσµτΦΘΩδ∞φ∈∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■";

/// Other ways to write a character above.
const ALIASES: [(char, char); 5] = [('β', 'ß'), ('μ', 'µ'), ('Π', 'π'), ('Ω', 'Ω'), ('ε', '∈')];

/// The byte before a picture whose code is below 32.
pub(crate) const PICTURE: u8 = 1;

/// The bytes that store a character, or `None` if the MSX has no such one.
pub(crate) fn encode(ch: char) -> Option<Vec<u8>> {
    if matches!(ch, ' '..='~') {
        return Some(vec![ch as u8]);
    }
    let ch = ALIASES
        .iter()
        .find_map(|(other, main)| (*other == ch).then_some(*main))
        .unwrap_or(ch);
    let place = |set: &str| {
        let at = set.chars().position(|c| c == ch)?;
        u8::try_from(at).ok()
    };
    place(HIGH)
        .map(|at| vec![0x80 + at])
        .or_else(|| place(LOW).map(|at| vec![PICTURE, 0x41 + at]))
}

/// The text for some of the machine's bytes.
pub(crate) fn decode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes.iter().copied().peekable();
    while let Some(byte) = rest.next() {
        let low = rest
            .peek()
            .filter(|next| byte == PICTURE && matches!(next, 0x41..=0x5F))
            .and_then(|next| LOW.chars().nth(usize::from(next - 0x41)));
        out.push(match (low, byte) {
            (Some(picture), _) => {
                rest.next();
                picture
            }
            (None, 0x80..) => HIGH
                .chars()
                .nth(usize::from(byte - 0x80))
                .unwrap_or(char::REPLACEMENT_CHARACTER),
            (None, _) => char::from(byte),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_goes_there_and_back() {
        assert_eq!((LOW.chars().count(), HIGH.chars().count()), (31, 127));
        for ch in LOW.chars().chain(HIGH.chars()).chain(' '..='~') {
            let bytes = encode(ch).expect("a character");
            assert_eq!(decode(&bytes), ch.to_string());
        }
        for (other, main) in ALIASES {
            assert_eq!(encode(other), encode(main));
        }
    }

    #[test]
    fn a_few_codes_by_name() {
        assert_eq!(encode('£'), Some(vec![0x9C]));
        assert_eq!(encode('é'), Some(vec![0x82]));
        assert_eq!(encode('█'), Some(vec![0xDB]));
        assert_eq!(encode('■'), Some(vec![0xFE]));
        assert_eq!(encode('♥'), Some(vec![1, 0x43]));
        assert_eq!(encode('€'), None);
        assert_eq!(encode('\t'), None);
        assert_eq!(decode(&[1, 0xFF, 1]), "\u{1}\u{FFFD}\u{1}");
    }
}
