//! Listing a line as text, as AMOS's editor shows it.
//!
//! Source: `Detok` in AMOS Professional's editor, `+Edit.s`, with its default
//! letter case: commands have capital initials, and names are in capitals.

use std::borrow::Cow;
use std::ops::Range;

use crate::body::Line;
use crate::edition::Edition;
use crate::names;
use crate::number;
use crate::others;
use crate::parameters::PARAMETERS;
use crate::token::{Base, NameKind, Token, TokenKind};

/// An opening bracket, which removes a space before it.
const OPENING_BRACKET: u16 = 0x0074;

/// A command's name, and how AMOS spaces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command<'n> {
    /// Its token code. For an extension, this is its place in the
    /// extension's own table.
    pub code: u16,
    /// Its name in small letters, with any spaces AMOS stores around it.
    pub name: &'n str,
    /// The spaces AMOS adds.
    pub spacing: Spacing,
}

/// The command in `commands` with this code.
pub(crate) fn find<'n>(commands: &'n [Command<'n>], code: u16) -> Option<&'n Command<'n>> {
    let at = commands.binary_search_by_key(&code, |command| command.code);
    at.ok().and_then(|at| commands.get(at))
}

/// What a command takes, in the notation of AMOS's own table. Slot 0 is AMOS
/// itself, and the others are for [`EXTENSIONS`] and [`OTHER_EXTENSIONS`].
///
/// The first letter says what the command is: `I` for an instruction, `V` for a
/// reserved variable, `O` for punctuation, or the type of value that a function
/// gives. A reserved variable's type is its second letter. Each letter after
/// that is the type of an argument, with `,` or `t` (for `To`) between them.
///
/// The types are `0` for a whole number, `1` for a decimal, `2` for a string,
/// `3` for a number or a string, `4` for either kind of number, and `5` for an
/// angle. AMOS converts between the kinds of number.
///
/// A command that can take different arguments has a code for each choice, all
/// with the same name. Commands that AMOS reads in a way of their own, such as
/// `Print`, take more than this says. Words that belong to another command, such
/// as `To`, have no entry and give `None`, as unknown codes do.
///
/// This is AMOS Professional's table. For the commands they have, the other
/// editions take the same arguments. Easy AMOS marks some decimals as `0`.
#[must_use]
pub fn parameters(slot: u8, code: u16) -> Option<&'static str> {
    [PARAMETERS, others::PARAMETERS].iter().find_map(|table| {
        let at = table.binary_search_by_key(&(slot, code), |&(place, _)| place);
        at.ok().and_then(|at| table.get(at)).map(|&(_, text)| text)
    })
}

/// The spaces AMOS adds around a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spacing {
    /// None. AMOS uses this for operators and most functions.
    Tight,
    /// One before, unless there is one already.
    Spaced,
    /// One before, unless there is one already, and one after.
    Instruction,
}

/// The names of an extension's commands, in order of their codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extension<'n> {
    /// The slot it is installed in.
    pub slot: u8,
    /// Its commands, in order of their codes.
    pub commands: &'n [Command<'n>],
}

/// The extensions supplied with AMOS Professional, in their usual slots:
/// Music, Compact, Request, Compiler and IOPorts.
pub static EXTENSIONS: &[Extension] = &[
    Extension {
        slot: 1,
        commands: names::MUSIC,
    },
    Extension {
        slot: 2,
        commands: names::COMPACT,
    },
    Extension {
        slot: 3,
        commands: names::REQUEST,
    },
    Extension {
        slot: 5,
        commands: names::COMPILER,
    },
    Extension {
        slot: 6,
        commands: names::IOPORTS,
    },
];

/// Extensions that were sold or published separately, in their usual slots:
/// AMOS 3D, TOME and the AMOS Club extension.
///
/// [`Lister::default`] does not name these. A program that uses one of these
/// slots may have had something else in it.
pub static OTHER_EXTENSIONS: &[Extension] = &[
    Extension {
        slot: 4,
        commands: names::AMOS_3D,
    },
    Extension {
        slot: 7,
        commands: others::TOME,
    },
    Extension {
        slot: 9,
        commands: others::AMOS_CLUB,
    },
];

/// Lists lines as text.
///
/// Its own commands are AMOS Professional's, unless you choose another
/// [`Edition`]. A saved program gives only the
/// slot number of an extension, so the names of extension commands rest on
/// what the caller says is in each slot.
#[derive(Clone, Copy, Debug)]
pub struct Lister<'n> {
    edition: Edition,
    extensions: &'n [Extension<'n>],
}

impl Default for Lister<'static> {
    /// Names the commands of the [`EXTENSIONS`] supplied with AMOS
    /// Professional.
    fn default() -> Self {
        Self::with_extensions(EXTENSIONS)
    }
}

impl<'n> Lister<'n> {
    /// Names the commands of `extensions` only. With none, no extension
    /// command has a name.
    #[must_use]
    pub const fn with_extensions(extensions: &'n [Extension<'n>]) -> Self {
        Self {
            edition: Edition::AmosPro,
            extensions,
        }
    }

    /// Shows commands under the names this edition gives them. A command that
    /// it does not have keeps AMOS Professional's name.
    #[must_use]
    pub const fn for_edition(self, edition: Edition) -> Self {
        Self { edition, ..self }
    }

    /// The text of `line`, in pieces.
    #[must_use]
    pub fn list<'a>(&self, line: &Line<'a>) -> Listing<'a> {
        let mut listing = Listing { pieces: Vec::new() };
        for _ in 1..line.indent() {
            listing.space();
        }
        // AMOS puts a space between a name and another name or a value.
        let mut after_name = false;
        for token in line.tokens() {
            let separate = after_name;
            after_name = false;
            match token.kind() {
                TokenKind::Command { code, .. } => {
                    listing.command(&token, self.edition.command(code));
                }
                TokenKind::Extension { slot, code } => {
                    let extension = self.extensions.iter().find(|e| e.slot == slot);
                    listing.command(&token, extension.and_then(|e| find(e.commands, code)));
                }
                TokenKind::Name { kind, name, flags } => {
                    if separate {
                        listing.space_unless_there();
                    }
                    listing.token(&token, name_text(kind, name, flags));
                    after_name = true;
                }
                TokenKind::Remark { text, .. } => {
                    let code = u16::from_be_bytes([token.bytes()[0], token.bytes()[1]]);
                    listing.command(&token, self.edition.command(code));
                    listing.extend(text);
                }
                TokenKind::End => {}
                TokenKind::Unread => listing.unnamed(&token),
                kind => {
                    if separate {
                        listing.space_unless_there();
                    }
                    match value_text(kind) {
                        Some(text) => listing.token(&token, Cow::Owned(text)),
                        None => listing.unnamed(&token),
                    }
                }
            }
        }
        listing
    }
}

/// A line as text, in pieces that say which bytes they come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing<'a> {
    pieces: Vec<Piece<'a>>,
}

impl<'a> Listing<'a> {
    /// The pieces, in order.
    #[must_use]
    pub fn pieces(&self) -> &[Piece<'a>] {
        &self.pieces
    }

    /// Whether every token has a text. If not, a [`Piece`] without one marks
    /// each place where something is missing.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.pieces.iter().all(|piece| piece.text.is_some())
    }

    /// The whole line. Text from the program keeps the bytes it was saved
    /// with, and pieces without a text are left out.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.pieces
            .iter()
            .filter_map(|piece| piece.text.as_deref())
            .collect::<Vec<_>>()
            .concat()
    }

    fn command(&mut self, token: &Token<'a>, command: Option<&Command<'_>>) {
        let Some(command) = command else {
            self.unnamed(token);
            return;
        };
        if let TokenKind::Command { code, .. } = token.kind()
            && code == OPENING_BRACKET
        {
            self.remove_space();
        }
        if command.spacing != Spacing::Tight {
            self.space_unless_there();
        }
        self.token(token, Cow::Owned(capital_initials(command.name)));
        // A remark's own text follows it directly.
        let remark = matches!(token.kind(), TokenKind::Remark { .. });
        if command.spacing == Spacing::Instruction && !remark {
            self.space();
        }
    }

    fn token(&mut self, token: &Token<'a>, text: Cow<'a, [u8]>) {
        self.pieces.push(Piece {
            source: Some(token.offset()..token.offset() + token.bytes().len()),
            text: Some(text),
        });
    }

    fn unnamed(&mut self, token: &Token<'a>) {
        self.pieces.push(Piece {
            source: Some(token.offset()..token.offset() + token.bytes().len()),
            text: None,
        });
    }

    /// Adds `text` to the last piece.
    fn extend(&mut self, text: &[u8]) {
        if let Some(last) = self.pieces.last_mut().and_then(|p| p.text.as_mut()) {
            last.to_mut().extend_from_slice(text);
        }
    }

    fn space(&mut self) {
        self.pieces.push(Piece {
            source: None,
            text: Some(Cow::Borrowed(b" ")),
        });
    }

    /// Adds a space, unless the line is empty or ends in one.
    fn space_unless_there(&mut self) {
        if self.last_byte().is_some_and(|byte| byte != b' ') {
            self.space();
        }
    }

    fn last_byte(&self) -> Option<u8> {
        let mut texts = self.pieces.iter().rev().filter_map(|p| p.text.as_deref());
        texts.find_map(|text| text.last().copied())
    }

    /// Removes a space from the end of the line, if there is one.
    fn remove_space(&mut self) {
        if self.last_byte() != Some(b' ') {
            return;
        }
        if self.pieces.last().is_some_and(|last| last.source.is_none()) {
            self.pieces.pop();
        } else if let Some(text) = self.pieces.last_mut().and_then(|p| p.text.as_mut()) {
            text.to_mut().pop();
        }
    }
}

/// A piece of a listed line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece<'a> {
    source: Option<Range<usize>>,
    text: Option<Cow<'a, [u8]>>,
}

impl Piece<'_> {
    /// The bytes it comes from, counted from the start of the file. `None` for
    /// a space that AMOS adds.
    #[must_use]
    pub fn source(&self) -> Option<Range<usize>> {
        self.source.clone()
    }

    /// Its text. `None` for a command without a name, or bytes that are not a
    /// whole token.
    #[must_use]
    pub fn text(&self) -> Option<&[u8]> {
        self.text.as_deref()
    }
}

/// `name` with a capital letter at its start and after each space, except
/// that AMOS never changes the letter after a space at the start.
fn capital_initials(name: &str) -> Vec<u8> {
    let mut text = name.as_bytes().to_vec();
    let mut capital = true;
    for (at, byte) in text.iter_mut().enumerate() {
        if capital {
            byte.make_ascii_uppercase();
        }
        capital = *byte == b' ' && at > 0;
    }
    text
}

/// A name in capitals, with the mark that shows what it is.
fn name_text<'a>(kind: NameKind, name: &[u8], flags: u8) -> Cow<'a, [u8]> {
    let mut text = name.to_ascii_uppercase();
    match (kind, flags & 3) {
        // A line number has no mark.
        (NameKind::Label, _) if name.first().is_some_and(u8::is_ascii_digit) => {}
        (NameKind::Label, _) => text.push(b':'),
        (_, 1) => text.push(b'#'),
        (_, 2) => text.push(b'$'),
        _ => {}
    }
    Cow::Owned(text)
}

/// The text of a value, or `None` if it cannot be listed.
///
/// AMOS drops the digits of a hexadecimal or binary number that has no command
/// before it, because its routine finds no digit count. This keeps them.
fn value_text(kind: TokenKind<'_>) -> Option<Vec<u8>> {
    let text = match kind {
        TokenKind::Text { quote, text } => return Some([&[quote], text, &[quote]].concat()),
        TokenKind::Float(bytes) => return number::single(bytes),
        TokenKind::Double(bytes) => return Some(number::double(bytes)),
        TokenKind::Integer { base, value } => match base {
            Base::Binary => format!("%{value:b}"),
            Base::Decimal => value.to_string(),
            Base::Hexadecimal => format!("${value:X}"),
        },
        _ => return None,
    };
    Some(text.into_bytes())
}
