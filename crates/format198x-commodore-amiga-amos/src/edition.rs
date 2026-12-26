//! The three editions of AMOS, and how their commands differ.
//!
//! Source: the command tables in AMOS The Creator 1.1 and Easy AMOS 1.01,
//! compared with AMOS Professional's on 2026-12-26. All three give a command
//! the same code, and each table goes on where the one before it stops.

use crate::listing::{Command, Spacing, find};
use crate::names;

/// The last code in AMOS The Creator 1.1's table.
const LAST_IN_AMOS: u16 = 0x23C4;
/// The last code in Easy AMOS 1.01's table.
const LAST_IN_EASY_AMOS: u16 = 0x2562;
/// Operators, such as `+`, have codes from here up, and every edition has them.
const OPERATORS: u16 = 0xFF00;

/// Commands that Easy AMOS 1.01 names differently.
static EASY_AMOS: &[Command] = &[
    easy(0x1BAE, "get bob palette"),
    easy(0x1BC8, "get bob palette"),
    easy(0x2562, "tutor"),
];

const fn easy(code: u16, name: &'static str) -> Command<'static> {
    Command {
        code,
        name,
        spacing: Spacing::Instruction,
    }
}

/// An edition of AMOS.
///
/// Each stands for the release we have compared. Other releases of the same
/// edition can have more commands or fewer.
///
/// A saved program does not say which edition it is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Edition {
    /// Easy AMOS 1.01.
    EasyAmos,
    /// AMOS The Creator 1.1.
    Amos,
    /// AMOS Professional 2.00.
    #[default]
    AmosPro,
}

impl Edition {
    /// The edition's built-in commands, under its own names, in order of their
    /// codes. Operators come last.
    pub fn commands(self) -> impl Iterator<Item = &'static Command<'static>> {
        let codes = names::BUILT_IN.iter().map(|command| command.code);
        codes
            .filter(move |&code| self.has_command(code))
            .filter_map(move |code| self.command(code))
    }

    /// Whether the edition has a built-in command with this code.
    ///
    /// A command that takes different arguments can have several codes, and an
    /// edition can have some of them without the rest.
    #[must_use]
    pub fn has_command(self, code: u16) -> bool {
        let last = match self {
            Self::EasyAmos => LAST_IN_EASY_AMOS,
            Self::Amos => LAST_IN_AMOS,
            Self::AmosPro => u16::MAX,
        };
        (code <= last || code >= OPERATORS) && find(names::BUILT_IN, code).is_some()
    }

    /// The command with this code, under the edition's own name. A command
    /// that the edition does not have keeps AMOS Professional's name.
    pub(crate) fn command(self, code: u16) -> Option<&'static Command<'static>> {
        let own = match self {
            Self::EasyAmos => find(EASY_AMOS, code),
            Self::Amos | Self::AmosPro => None,
        };
        own.or_else(|| find(names::BUILT_IN, code))
    }
}
