//! Tokens: a 2-byte code, then any data that code carries.
//!
//! Sources: `TInst` and `Detok` in AMOS Professional's `+Token.s`, which give
//! each code's data, and the `_Tk` values in its `+Equ.s`.

/// `Procedure`. Its data is the procedure's length and flags.
pub(crate) const PROCEDURE: u16 = 0x0376;
/// `End Proc`.
pub(crate) const END_PROC: u16 = 0x0390;

const VARIABLE: u16 = 0x0006;
const LABEL: u16 = 0x000C;
const PROCEDURE_CALL: u16 = 0x0012;
const LABEL_REFERENCE: u16 = 0x0018;
const BINARY: u16 = 0x001E;
const DOUBLE_QUOTED: u16 = 0x0026;
const SINGLE_QUOTED: u16 = 0x002E;
const HEXADECIMAL: u16 = 0x0036;
const DECIMAL: u16 = 0x003E;
const FLOAT: u16 = 0x0046;
const EXTENSION: u16 = 0x004E;
const FOR: u16 = 0x023C;
const REPEAT: u16 = 0x0250;
const WHILE: u16 = 0x0268;
const DO: u16 = 0x027E;
const EXIT_IF: u16 = 0x0290;
const EXIT: u16 = 0x029E;
const IF: u16 = 0x02BE;
const ELSE: u16 = 0x02D0;
const ON: u16 = 0x0316;
const DATA: u16 = 0x0404;
const REM: u16 = 0x064A;
const APOSTROPHE_REM: u16 = 0x0652;
const ELSE_IF: u16 = 0x25A4;
const FIRST_EQUATE: u16 = 0x2A40;
const LAST_EQUATE: u16 = 0x2A64;
const DOUBLE: u16 = 0x2B6A;

/// The 2-byte value at `at`, high byte first.
pub(crate) fn word(bytes: &[u8], at: usize) -> Option<u16> {
    bytes
        .get(at..)?
        .first_chunk()
        .map(|b| u16::from_be_bytes(*b))
}

/// One token of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'a> {
    offset: usize,
    bytes: &'a [u8],
    kind: TokenKind<'a>,
}

impl<'a> Token<'a> {
    /// Where the token starts, counted from the start of the file.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// The token as stored: its code and data.
    #[must_use]
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// What the token is.
    #[must_use]
    pub const fn kind(&self) -> TokenKind<'a> {
        self.kind
    }
}

/// What a token is. Text is given as the bytes in the file, because AMOS does
/// not record which character set they use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenKind<'a> {
    /// A command, function, operator or punctuation mark.
    Command {
        /// The code, which is its place in AMOS's table. Operators have a
        /// table of their own, and codes from `0x8000`.
        code: u16,
        /// Any data it carries, such as how far a loop reaches.
        data: &'a [u8],
    },
    /// A command from an extension.
    Extension {
        /// The extension's slot number. It does not say which extension was
        /// in that slot.
        slot: u8,
        /// The command's place in the extension's own table.
        code: u16,
    },
    /// A name.
    Name {
        /// What it names.
        kind: NameKind,
        /// The name.
        name: &'a [u8],
        /// AMOS's flags for it. The low two bits give a variable's type: 1 for
        /// a floating-point number, 2 for a string, and otherwise an integer.
        flags: u8,
    },
    /// A whole number.
    Integer {
        /// How it was written.
        base: Base,
        /// Its value.
        value: i32,
    },
    /// A single-precision number, as stored. AMOS uses Motorola's fast
    /// floating-point format or IEEE's, depending on the program's settings.
    Float([u8; 4]),
    /// A double-precision number, as stored.
    Double([u8; 8]),
    /// A quoted string.
    Text {
        /// The quotation mark: `"` or `'`.
        quote: u8,
        /// The string, without its quotation marks.
        text: &'a [u8],
    },
    /// A remark, after its `Rem` or `'`.
    Remark {
        /// Whether it was written with `'` instead of `Rem`.
        apostrophe: bool,
        /// The text after that.
        text: &'a [u8],
    },
    /// The end of the line. It is normally zero, but a few programs have
    /// another value there after `End Proc`.
    End,
    /// Bytes that are not a whole token. They run up to the end of the line.
    Unread,
}

/// What a name refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NameKind {
    /// A variable, or a procedure where it is defined.
    Variable,
    /// A label or line number, where it is defined.
    Label,
    /// A procedure being called.
    ProcedureCall,
    /// A label being referred to.
    LabelReference,
}

/// How a whole number was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Base {
    /// `%1010`.
    Binary,
    /// `10`.
    Decimal,
    /// `$A`.
    Hexadecimal,
}

/// Reads a line's tokens in order. The last one is always
/// [`TokenKind::End`], and together they hold every byte.
#[derive(Clone, Debug)]
pub struct Tokens<'a> {
    offset: usize,
    rest: &'a [u8],
}

impl<'a> Tokens<'a> {
    pub(crate) const fn new(offset: usize, rest: &'a [u8]) -> Self {
        Self { offset, rest }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        // The last two bytes end the line, whatever they hold.
        let (inside, end) = self.rest.split_last_chunk::<2>()?;
        let (len, kind) = if inside.is_empty() {
            (end.len(), TokenKind::End)
        } else {
            read(inside).unwrap_or((inside.len(), TokenKind::Unread))
        };
        let (bytes, rest) = self.rest.split_at_checked(len)?;
        let offset = self.offset;
        self.offset += len;
        self.rest = rest;
        Some(Token {
            offset,
            bytes,
            kind,
        })
    }
}

impl core::iter::FusedIterator for Tokens<'_> {}

/// Reads the token at the start of `bytes`: its whole length, and what it is.
/// `None` if there is not a whole token.
fn read(bytes: &[u8]) -> Option<(usize, TokenKind<'_>)> {
    let code = word(bytes, 0)?;
    let data = bytes.get(2..)?;
    let whole = |len: usize, kind| bytes.get(..2 + len).map(|_| (2 + len, kind));
    let command = |len: usize| {
        let data = data.get(..len)?;
        Some((2 + len, TokenKind::Command { code, data }))
    };
    let integer = |base| {
        let value = i32::from_be_bytes(*data.first_chunk()?);
        whole(4, TokenKind::Integer { base, value })
    };
    let name = |kind| {
        let (head, rest) = data.split_first_chunk::<4>()?;
        let len = usize::from(head[2]);
        let kind = TokenKind::Name {
            kind,
            name: until_zero(rest.get(..len)?),
            flags: head[3],
        };
        whole(4 + len, kind)
    };
    // A length, that many bytes, then one more if needed to make them even.
    let text = || {
        let len = usize::from(word(data, 0)?);
        let text = data.get(2..2 + len)?;
        Some((2 + len.next_multiple_of(2), text))
    };
    match code {
        // A zero ends the line, so it cannot come before the last two bytes.
        0 => None,
        VARIABLE => name(NameKind::Variable),
        LABEL => name(NameKind::Label),
        PROCEDURE_CALL => name(NameKind::ProcedureCall),
        LABEL_REFERENCE => name(NameKind::LabelReference),
        BINARY => integer(Base::Binary),
        HEXADECIMAL => integer(Base::Hexadecimal),
        DECIMAL => integer(Base::Decimal),
        DOUBLE_QUOTED | SINGLE_QUOTED => {
            let (len, text) = text()?;
            let quote = if code == DOUBLE_QUOTED { b'"' } else { b'\'' };
            whole(len, TokenKind::Text { quote, text })
        }
        REM | APOSTROPHE_REM => {
            let (len, text) = text()?;
            let kind = TokenKind::Remark {
                apostrophe: code == APOSTROPHE_REM,
                text: until_zero(text),
            };
            whole(len, kind)
        }
        FLOAT => whole(4, TokenKind::Float(*data.first_chunk()?)),
        DOUBLE => whole(8, TokenKind::Double(*data.first_chunk()?)),
        EXTENSION => {
            let kind = TokenKind::Extension {
                slot: *data.first()?,
                code: word(data, 2)?,
            };
            whole(4, kind)
        }
        PROCEDURE => command(8),
        FIRST_EQUATE..=LAST_EQUATE => command(6),
        EXIT | EXIT_IF | ON => command(4),
        FOR | REPEAT | WHILE | DO | IF | ELSE | ELSE_IF | DATA => command(2),
        _ => command(0),
    }
}

/// `bytes` up to the first zero, which AMOS uses to fill a name or remark.
fn until_zero(bytes: &[u8]) -> &[u8] {
    bytes.split(|&byte| byte == 0).next().unwrap_or(bytes)
}
