//! The keyword and symbol tables, in the ROM's order, which decides what a
//! word matches: BASIC takes the first entry that fits.
//!
//! BASIC 1.0's tables are at `&E354` and `&E64B` in the CPC 464's ROM, and
//! BASIC 1.1's at `&E418` and `&E736` in the CPC 6128's.

use crate::Basic;

/// One word BASIC knows.
pub(crate) struct Keyword {
    /// Its text. A blank stands for any number of spaces, or none.
    pub text: &'static str,
    /// Its token. One below `&80` is a function, stored after `&FF`.
    pub token: u8,
    /// Whether only BASIC 1.1 has it.
    new: bool,
}

const fn both(text: &'static str, token: u8) -> Keyword {
    Keyword {
        text,
        token,
        new: false,
    }
}

const fn new(text: &'static str, token: u8) -> Keyword {
    Keyword {
        text,
        token,
        new: true,
    }
}

/// Every word, grouped by first letter. A tab in the ROM's table is a blank
/// that `LIST` does not print; it is written `~` here.
pub(crate) const KEYWORDS: &[Keyword] = &[
    both("AUTO", 0x81),
    both("ATN", 0x02),
    both("ASC", 0x01),
    both("AND", 0xFA),
    both("AFTER", 0x80),
    both("ABS", 0x00),
    both("BORDER", 0x82),
    both("BIN$", 0x71),
    new("CURSOR", 0xE1),
    both("CREAL", 0x06),
    both("COS", 0x05),
    new("COPYCHR$", 0x7E),
    both("CONT", 0x8B),
    both("CLS", 0x8A),
    both("CLOSEOUT", 0x89),
    both("CLOSEIN", 0x88),
    both("CLG", 0x87),
    both("CLEAR", 0x86),
    both("CINT", 0x04),
    both("CHR$", 0x03),
    both("CHAIN", 0x85),
    both("CAT", 0x84),
    both("CALL", 0x83),
    both("DRAWR", 0x95),
    both("DRAW", 0x94),
    both("DIM", 0x93),
    both("DI", 0xDB),
    new("DERR", 0x49),
    both("DELETE", 0x92),
    both("DEG", 0x91),
    both("DEFSTR", 0x90),
    both("DEFREAL", 0x8F),
    both("DEFINT", 0x8E),
    both("DEF", 0x8D),
    both("DEC$", 0x72),
    both("DATA", 0x8C),
    both("EXP", 0x07),
    both("EVERY", 0x9D),
    both("ERROR", 0x9C),
    both("ERR", 0x41),
    both("ERL", 0xE3),
    both("ERASE", 0x9B),
    both("EOF", 0x40),
    both("ENV", 0x9A),
    both("ENT", 0x99),
    both("END", 0x98),
    both("ELSE", 0x97),
    both("EI", 0xDC),
    both("EDIT", 0x96),
    both("FRE", 0x09),
    new("FRAME", 0xE0),
    both("FOR", 0x9E),
    both("FN", 0xE4),
    both("FIX", 0x08),
    new("FILL", 0xDD),
    new("GRAPHICS", 0xDE),
    both("GO~TO", 0xA0),
    both("GO~SUB", 0x9F),
    both("HIMEM", 0x42),
    both("HEX$", 0x73),
    both("INT", 0x0C),
    both("INSTR", 0x74),
    both("INPUT", 0xA3),
    both("INP", 0x0B),
    both("INKEY$", 0x43),
    both("INKEY", 0x0A),
    both("INK", 0xA2),
    both("IF", 0xA1),
    both("JOY", 0x0D),
    both("KEY", 0xA4),
    both("LOWER$", 0x11),
    both("LOG10", 0x10),
    both("LOG", 0x0F),
    both("LOCATE", 0xA9),
    both("LOAD", 0xA8),
    both("LIST", 0xA7),
    both("LINE", 0xA6),
    both("LET", 0xA5),
    both("LEN", 0x0E),
    both("LEFT$", 0x75),
    both("MOVER", 0xAF),
    both("MOVE", 0xAE),
    both("MODE", 0xAD),
    both("MOD", 0xFB),
    both("MIN", 0x77),
    both("MID$", 0xAC),
    both("MERGE", 0xAB),
    both("MEMORY", 0xAA),
    both("MAX", 0x76),
    new("MASK", 0xDF),
    both("NOT", 0xFE),
    both("NEW", 0xB1),
    both("NEXT", 0xB0),
    both("OUT", 0xB9),
    both("ORIGIN", 0xB8),
    both("OR", 0xFC),
    both("OPENOUT", 0xB7),
    both("OPENIN", 0xB6),
    both("ON SQ", 0xB5),
    both("ON ERROR GO~TO 0", 0xB4),
    both("ON BREAK", 0xB3),
    both("ON", 0xB2),
    both("PRINT", 0xBF),
    both("POS", 0x78),
    both("POKE", 0xBE),
    both("PLOTR", 0xBD),
    both("PLOT", 0xBC),
    both("PI", 0x44),
    both("PEN", 0xBB),
    both("PEEK", 0x12),
    both("PAPER", 0xBA),
    both("RUN", 0xCA),
    both("ROUND", 0x7A),
    both("RND", 0x45),
    both("RIGHT$", 0x79),
    both("RETURN", 0xC9),
    both("RESUME", 0xC8),
    both("RESTORE", 0xC7),
    both("RENUM", 0xC6),
    both("REMAIN", 0x13),
    both("REM", 0xC5),
    both("RELEASE", 0xC4),
    both("READ", 0xC3),
    both("RANDOMIZE", 0xC2),
    both("RAD", 0xC1),
    both("SYMBOL", 0xCF),
    both("SWAP", 0xE7),
    both("STRING$", 0x7B),
    both("STR$", 0x19),
    both("STOP", 0xCE),
    both("STEP", 0xE6),
    both("SQR", 0x18),
    both("SQ", 0x17),
    both("SPEED", 0xCD),
    both("SPC", 0xE5),
    both("SPACE$", 0x16),
    both("SOUND", 0xCC),
    both("SIN", 0x15),
    both("SGN", 0x14),
    both("SAVE", 0xCB),
    both("TRON", 0xD3),
    both("TROFF", 0xD2),
    both("TO", 0xEC),
    both("TIME", 0x46),
    both("THEN", 0xEB),
    both("TESTR", 0x7D),
    both("TEST", 0x7C),
    both("TAN", 0x1A),
    both("TAGOFF", 0xD1),
    both("TAG", 0xD0),
    both("TAB", 0xEA),
    both("USING", 0xED),
    both("UPPER$", 0x1C),
    both("UNT", 0x1B),
    both("VPOS", 0x7F),
    both("VAL", 0x1D),
    both("WRITE", 0xD9),
    both("WINDOW", 0xD8),
    both("WIDTH", 0xD7),
    both("WHILE", 0xD6),
    both("WEND", 0xD5),
    both("WAIT", 0xD4),
    both("XPOS", 0x47),
    both("XOR", 0xFD),
    both("YPOS", 0x48),
    both("ZONE", 0xDA),
];

const SYMBOLS_1_0: &[(&str, u8)] = &[
    ("^", 0xF8),
    ("\\", 0xF9),
    (">~=", 0xF0),
    ("= >", 0xF0),
    (">", 0xEE),
    ("=", 0xEF),
    ("<~>", 0xF2),
    ("<~=", 0xF3),
    ("= <", 0xF3),
    ("<", 0xF1),
    ("/", 0xF7),
    (":", 0x01),
    ("*", 0xF6),
    ("-", 0xF5),
    ("+", 0xF4),
    ("'", 0xC0),
];

const SYMBOLS_1_1: &[(&str, u8)] = &[
    ("^", 0xF8),
    ("\\", 0xF9),
    (">~=", 0xF0),
    ("= >", 0xF0),
    (">", 0xEE),
    ("<~>", 0xF2),
    ("<~=", 0xF3),
    ("= <", 0xF3),
    ("=", 0xEF),
    ("<", 0xF1),
    ("/", 0xF7),
    (":", 0x01),
    ("*", 0xF6),
    ("-", 0xF5),
    ("+", 0xF4),
    ("'", 0xC0),
];

impl Basic {
    /// The words this version knows.
    pub(crate) fn keywords(self) -> impl Iterator<Item = &'static Keyword> {
        KEYWORDS
            .iter()
            .filter(move |k| !k.new || self == Basic::V1_1)
    }

    /// The symbols this version knows. The two differ only in where `=`
    /// comes: BASIC 1.0 finds it before `=<`, and so stores that as two
    /// symbols.
    pub(crate) fn symbols(self) -> &'static [(&'static str, u8)] {
        match self {
            Basic::V1_0 => SYMBOLS_1_0,
            Basic::V1_1 => SYMBOLS_1_1,
        }
    }
}
