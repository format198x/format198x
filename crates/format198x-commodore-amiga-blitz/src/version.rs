//! What each version of Blitz calls its commands, and what they take.

use core::ops::Range;

use crate::commands;

/// A version of Blitz, with the libraries that came with it.
///
/// A saved program does not say which version saved it. A command keeps its
/// number in most later versions, but a library from someone else can use any
/// number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Version {
    /// Blitz Basic 2.10 (Acid Software, 1995).
    BlitzBasic2_10,
}

impl Version {
    /// Every command of this version, in order of number.
    #[must_use]
    pub const fn commands(self) -> &'static [Command] {
        match self {
            Self::BlitzBasic2_10 => commands::BLITZ_BASIC_2_10,
        }
    }

    /// The command with this number.
    #[must_use]
    pub fn command(self, number: u16) -> Option<&'static Command> {
        let commands = self.commands();
        let place = commands.binary_search_by_key(&number, Command::number);
        place.ok().and_then(|place| commands.get(place))
    }
}

/// A command of Blitz, as its library describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    number: u16,
    name: &'static str,
    kind: u16,
    forms: &'static [Form],
}

impl Command {
    /// A bit of [`Command::kind`]: it can be a statement of its own.
    pub const STATEMENT: u8 = 1;
    /// A bit of [`Command::kind`]: it can give a value.
    pub const FUNCTION: u8 = 2;
    /// A bit of [`Command::kind`]: it calls the Amiga's own system.
    pub const SYSTEM: u8 = 4;
    /// A bit of [`Command::kind`]: a type can follow its name, as in `Peek.w`.
    /// Without [`STATEMENT`](Self::STATEMENT) or [`FUNCTION`](Self::FUNCTION),
    /// it is only the name of a kind of object.
    pub const SIZED: u8 = 8;
    /// A bit of [`Command::kind`]: it names a kind of numbered object, which
    /// `Free` and `Use` can take. The library file keeps this apart.
    pub const OBJECT: u8 = 16;

    pub(crate) const fn new(
        number: u16,
        name: &'static str,
        kind: u16,
        forms: &'static [Form],
    ) -> Self {
        Self {
            number,
            name,
            kind,
            forms,
        }
    }

    /// The number that a saved program has in place of the name.
    #[must_use]
    pub const fn number(&self) -> u16 {
        self.number
    }

    /// The name, as the editor shows it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// What the command can do, in bits such as [`Command::STATEMENT`].
    ///
    /// It is 0 for the compiler's own words, such as `If`. The compiler has
    /// rules of its own for each of those.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        self.kind.to_be_bytes()[1]
    }

    /// The type of value that a function gives, as in [`Form::values`]. It
    /// means nothing if the command calls the system or takes a type.
    #[must_use]
    pub const fn gives(&self) -> u8 {
        self.kind.to_be_bytes()[0]
    }

    /// The ways to give the command its values. It is empty for the compiler's
    /// own words.
    #[must_use]
    pub const fn forms(&self) -> &'static [Form] {
        self.forms
    }
}

/// One way to give a [`Command`] its values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    first: u8,
    count: u8,
    values: &'static [u8],
}

impl Form {
    pub(crate) const fn new(first: u8, count: u8, values: &'static [u8]) -> Self {
        Self {
            first,
            count,
            values,
        }
    }

    /// The type of each value, as the library file has it.
    ///
    /// The low four bits are the type: 0 for the type after the command's
    /// name, 1 to 5 for `.b`, `.w`, `.l`, `.q` and `.f`, 7 for a string, and 8
    /// for any type. Add 32 for an array, and 128 for a variable that the
    /// command can change.
    #[must_use]
    pub const fn values(&self) -> &'static [u8] {
        self.values
    }

    /// Which of the values can repeat as a group, as in `NPrint a,b,c`.
    #[must_use]
    pub fn repeats(&self) -> Option<Range<usize>> {
        let first = usize::from(self.first);
        (self.count != 0).then(|| first..first + usize::from(self.count))
    }
}
