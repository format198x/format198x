//! BBC BASIC II's keyword table, in the order the ROM searches it.
//!
//! The ROM keeps the table at `&8071`: each keyword, its token and a flag
//! byte. Mark Plumbley's *The BASIC ROM User Guide* (Adder Publishing, 1984),
//! section 2.3.1, describes the flags, and its Table 2.1 lists the tokens.
//! The order matters because an abbreviation means the first keyword it fits:
//! `P.` is PRINT because PRINT comes before PAGE and PLOT.

/// Not a keyword when a name character follows, so `TIMER` is a variable.
pub const CONDITIONAL: u8 = 0x01;
/// The statement has started: a `*` after this is multiplication.
pub const MIDDLE: u8 = 0x02;
/// A new statement starts after this, as after THEN.
pub const START: u8 = 0x04;
/// The name that follows is not searched for keywords (FN and PROC).
pub const NAME: u8 = 0x08;
/// Numbers that follow are line numbers, as after GOTO.
pub const LINE_NUMBER: u8 = 0x10;
/// The rest of the line is stored as typed (REM and DATA).
pub const LITERAL: u8 = 0x20;
/// Stored as token + `&40` at the start of a statement, as in `TIME=0`.
pub const PSEUDO_VARIABLE: u8 = 0x40;

/// One entry of the ROM's table.
pub struct Keyword {
    pub text: &'static str,
    pub token: u8,
    pub flags: u8,
}

const fn kw(text: &'static str, token: u8, flags: u8) -> Keyword {
    Keyword { text, token, flags }
}

/// Every keyword the tokeniser searches for. The ROM's table carries on past
/// WIDTH with the statement forms of PAGE, PTR, TIME, LOMEM and HIMEM, but
/// only LIST reads those: the tokeniser's search stops at WIDTH.
pub const KEYWORDS: &[Keyword] = &[
    kw("AND", 0x80, 0),
    kw("ABS", 0x94, 0),
    kw("ACS", 0x95, 0),
    kw("ADVAL", 0x96, 0),
    kw("ASC", 0x97, 0),
    kw("ASN", 0x98, 0),
    kw("ATN", 0x99, 0),
    kw("AUTO", 0xC6, LINE_NUMBER),
    kw("BGET", 0x9A, CONDITIONAL),
    kw("BPUT", 0xD5, CONDITIONAL | MIDDLE),
    kw("COLOUR", 0xFB, MIDDLE),
    kw("CALL", 0xD6, MIDDLE),
    kw("CHAIN", 0xD7, MIDDLE),
    kw("CHR$", 0xBD, 0),
    kw("CLEAR", 0xD8, CONDITIONAL),
    kw("CLOSE", 0xD9, CONDITIONAL | MIDDLE),
    kw("CLG", 0xDA, CONDITIONAL),
    kw("CLS", 0xDB, CONDITIONAL),
    kw("COS", 0x9B, 0),
    kw("COUNT", 0x9C, CONDITIONAL),
    kw("DATA", 0xDC, LITERAL),
    kw("DEG", 0x9D, 0),
    kw("DEF", 0xDD, 0),
    kw("DELETE", 0xC7, LINE_NUMBER),
    kw("DIV", 0x81, 0),
    kw("DIM", 0xDE, MIDDLE),
    kw("DRAW", 0xDF, MIDDLE),
    kw("ENDPROC", 0xE1, CONDITIONAL),
    kw("END", 0xE0, CONDITIONAL),
    kw("ENVELOPE", 0xE2, MIDDLE),
    kw("ELSE", 0x8B, START | LINE_NUMBER),
    kw("EVAL", 0xA0, 0),
    kw("ERL", 0x9E, CONDITIONAL),
    kw("ERROR", 0x85, START),
    kw("EOF", 0xC5, CONDITIONAL),
    kw("EOR", 0x82, 0),
    kw("ERR", 0x9F, CONDITIONAL),
    kw("EXP", 0xA1, 0),
    kw("EXT", 0xA2, CONDITIONAL),
    kw("FOR", 0xE3, MIDDLE),
    kw("FALSE", 0xA3, CONDITIONAL),
    kw("FN", 0xA4, NAME),
    kw("GOTO", 0xE5, MIDDLE | LINE_NUMBER),
    kw("GET$", 0xBE, 0),
    kw("GET", 0xA5, 0),
    kw("GOSUB", 0xE4, MIDDLE | LINE_NUMBER),
    kw("GCOL", 0xE6, MIDDLE),
    kw("HIMEM", 0x93, CONDITIONAL | MIDDLE | PSEUDO_VARIABLE),
    kw("INPUT", 0xE8, MIDDLE),
    kw("IF", 0xE7, MIDDLE),
    kw("INKEY$", 0xBF, 0),
    kw("INKEY", 0xA6, 0),
    kw("INT", 0xA8, 0),
    kw("INSTR(", 0xA7, 0),
    kw("LIST", 0xC9, LINE_NUMBER),
    kw("LINE", 0x86, 0),
    kw("LOAD", 0xC8, MIDDLE),
    kw("LOMEM", 0x92, CONDITIONAL | MIDDLE | PSEUDO_VARIABLE),
    kw("LOCAL", 0xEA, MIDDLE),
    kw("LEFT$(", 0xC0, 0),
    kw("LEN", 0xA9, 0),
    kw("LET", 0xE9, START),
    kw("LOG", 0xAB, 0),
    kw("LN", 0xAA, 0),
    kw("MID$(", 0xC1, 0),
    kw("MODE", 0xEB, MIDDLE),
    kw("MOD", 0x83, 0),
    kw("MOVE", 0xEC, MIDDLE),
    kw("NEXT", 0xED, MIDDLE),
    kw("NEW", 0xCA, CONDITIONAL),
    kw("NOT", 0xAC, 0),
    kw("OLD", 0xCB, CONDITIONAL),
    kw("ON", 0xEE, MIDDLE),
    kw("OFF", 0x87, 0),
    kw("OR", 0x84, 0),
    kw("OPENIN", 0x8E, 0),
    kw("OPENOUT", 0xAE, 0),
    kw("OPENUP", 0xAD, 0),
    kw("OSCLI", 0xFF, MIDDLE),
    kw("PRINT", 0xF1, MIDDLE),
    kw("PAGE", 0x90, CONDITIONAL | MIDDLE | PSEUDO_VARIABLE),
    kw("PTR", 0x8F, CONDITIONAL | MIDDLE | PSEUDO_VARIABLE),
    kw("PI", 0xAF, CONDITIONAL),
    kw("PLOT", 0xF0, MIDDLE),
    kw("POINT(", 0xB0, 0),
    kw("PROC", 0xF2, MIDDLE | NAME),
    kw("POS", 0xB1, CONDITIONAL),
    kw("RETURN", 0xF8, CONDITIONAL),
    kw("REPEAT", 0xF5, 0),
    kw("REPORT", 0xF6, CONDITIONAL),
    kw("READ", 0xF3, MIDDLE),
    kw("REM", 0xF4, LITERAL),
    kw("RUN", 0xF9, CONDITIONAL),
    kw("RAD", 0xB2, 0),
    kw("RESTORE", 0xF7, MIDDLE | LINE_NUMBER),
    kw("RIGHT$(", 0xC2, 0),
    kw("RND", 0xB3, CONDITIONAL),
    kw("RENUMBER", 0xCC, LINE_NUMBER),
    kw("STEP", 0x88, 0),
    kw("SAVE", 0xCD, MIDDLE),
    kw("SGN", 0xB4, 0),
    kw("SIN", 0xB5, 0),
    kw("SQR", 0xB6, 0),
    kw("SPC", 0x89, 0),
    kw("STR$", 0xC3, 0),
    kw("STRING$(", 0xC4, 0),
    kw("SOUND", 0xD4, MIDDLE),
    kw("STOP", 0xFA, CONDITIONAL),
    kw("TAN", 0xB7, 0),
    kw("THEN", 0x8C, START | LINE_NUMBER),
    kw("TO", 0xB8, 0),
    kw("TAB(", 0x8A, 0),
    kw("TRACE", 0xFC, MIDDLE | LINE_NUMBER),
    kw("TIME", 0x91, CONDITIONAL | MIDDLE | PSEUDO_VARIABLE),
    kw("TRUE", 0xB9, CONDITIONAL),
    kw("UNTIL", 0xFD, MIDDLE),
    kw("USR", 0xBA, 0),
    kw("VDU", 0xEF, MIDDLE),
    kw("VAL", 0xBB, 0),
    kw("VPOS", 0xBC, CONDITIONAL),
    kw("WIDTH", 0xFE, MIDDLE),
];

/// The text LIST prints for a token, or `None` for a byte that is not one.
pub fn keyword_text(token: u8) -> Option<&'static str> {
    // The statement forms &CF to &D3 share their function forms' names.
    let token = match token {
        0xCF..=0xD3 => token - 0x40,
        _ => token,
    };
    KEYWORDS.iter().find(|k| k.token == token).map(|k| k.text)
}
