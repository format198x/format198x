#!/usr/bin/env python3
"""Make the table of commands from Blitz Basic 2.10's own files.

    scripts/blitz-commands.py DIRECTORY > crates/format198x-commodore-amiga-blitz/src/commands.rs

DIRECTORY holds `Blitz2`, `deflibs` and `acidlibs`, from disk 1 of Blitz Basic 2.10 (Acid
Software, 1995). It was sold commercially, so those files are not in this repository, and
CI cannot run this script.

The table has each command's number, kind, name and types of value, and nothing else from
the files. The layout of a library is described by the macros in AmiBlitz 3's
`Sourcecodes/Amiblitz3/BlitzLibs/Residents/blitzbasic/libmacs.ab3`.
"""

import hashlib
import sys
from pathlib import Path

FILES = {
    "Blitz2": "0c08492ea83ce85e795fb9fd9ac5e8c2fc3ec63d117dbc47b865655cb4d88c2b",
    "acidlibs": "98aeae72f957749a4988264bd2bfcccca31b18576438d0665182d0917a340676",
    "deflibs": "40b1ec569a2bb9da48e4f8f68e5a9b4e962b3cf0790afdfa5f9da5f1c4e2dcf5",
}
TOKEN = 0x8000
# Where the commands start, after what describes the library itself.
FIRST_COMMAND = 0x30
END = 0xFFFF
# The bits of a command's kind.
CALLS_THE_SYSTEM = 4
TAKES_A_TYPE = 8
# This one is ours. It marks a name that `Free`, `Use` and the like can take.
HAS_OBJECTS = 16
LONG = 3
# The compiler's first word, with its number before it.
FIRST_WORD = b"\0\1NEWTYPE\0"


def word(data, at):
    return int.from_bytes(data[at : at + 2], "big")


def number(data, at):
    return int.from_bytes(data[at : at + 4], "big")


def code_of(program):
    """The first part of an Amiga program, which holds everything that we need."""
    assert number(program, 0) == 0x3F3
    start = 20 + 4 * number(program, 8)
    assert number(program, start) & 0x3FFFFFFF == 0x3E9
    length = 4 * (number(program, start + 4) & 0x3FFFFFFF)
    return program[start + 8 : start + 8 + length]


class Reader:
    def __init__(self, data, at):
        self.data = data
        self.at = at

    def word(self):
        self.at += 2
        return word(self.data, self.at - 2)

    def text(self):
        end = self.data.index(0, self.at)
        text = self.data[self.at : end].decode("ascii")
        self.at = end + 1
        return text

    def skip_text(self):
        self.at = self.data.index(0, self.at) + 1

    def even(self):
        self.at += self.at & 1

    def pairs(self):
        while self.word():
            self.at += 2


def libraries(data):
    """The code of each library in a file."""
    at = 0
    while size := number(data, at):
        yield code_of(data[at + 4 : at + 4 + size])
        at += 4 + size


def forms(reader):
    """The ways to give a command its values: (first repeated, how many repeat, types)."""
    while (count := reader.word()) != END:
        length = count & 0xFF
        types = list(reader.data[reader.at : reader.at + length])
        reader.at += length
        reader.even()
        reader.pairs()
        reader.at += 12
        yield (count >> 12, count >> 8 & 7, types)


def library_commands(code):
    """The place, kind, name and forms of each command of a library."""
    reader = Reader(code, FIRST_COMMAND)
    place = 0
    rows = []
    while (kind := reader.word()) != END:
        place += 1
        reader.at += 4
        if kind == 0:
            # Code that has no name.
            reader.pairs()
            reader.at += 12
            continue
        if kind & CALLS_THE_SYSTEM:
            reader.at += 4
            start = reader.at
            while reader.data[reader.at] < 0x80:
                reader.at += 1
            found = [(0, 0, [LONG] * (reader.at - start))]
            reader.at += 1
            reader.even()
        elif kind == TAKES_A_TYPE:
            # Only the name of a kind of object.
            found = []
        else:
            found = list(forms(reader))
        reader.at += 6
        name = reader.text()
        reader.skip_text()
        reader.even()
        rows.append([place, kind, name, found])
    # A library that keeps numbered objects ends with a pointer to their name.
    name_at = number(code, reader.at)
    if name_at:
        objects = Reader(code, name_at).text()
        [row] = [row for row in rows if row[2] == objects]
        row[1] |= HAS_OBJECTS
    return rows


def own_words(code):
    """The number and name of each of the compiler's own words, which are a linked list."""
    at = code.index(FIRST_WORD) - 4
    while True:
        yield word(code, at + 4), Reader(code, at + 6).text()
        at = number(code, at)
        if not at:
            return


def main():
    root = Path(sys.argv[1])
    data = {name: (root / name).read_bytes() for name in FILES}
    for name, digest in FILES.items():
        assert hashlib.sha256(data[name]).hexdigest() == digest, f"{name} is another version"
    rows = {}
    for code, name in own_words(code_of(data["Blitz2"])):
        rows[TOKEN + code] = (0, name, [])
    for file in ("acidlibs", "deflibs"):
        for code in libraries(data[file]):
            library = word(code, 4)
            if library >= TOKEN:
                # Only other libraries use those.
                continue
            for place, kind, name, found in library_commands(code):
                token = TOKEN + (library << 7) + place
                assert token not in rows, name
                rows[token] = (kind, name, found)

    print("//! The commands of Blitz Basic 2.10, by number.")
    print("//!")
    print("//! Made by `scripts/blitz-commands.py` from the compiler and the libraries of Blitz")
    print("//! Basic 2.10 (Acid Software, 1995). Do not edit by hand.")
    print()
    print("use crate::{Command as C, Form as F};")
    print()
    print("#[rustfmt::skip]")
    print("pub(crate) static BLITZ_BASIC_2_10: &[C] = &[")
    for token, (kind, name, found) in sorted(rows.items()):
        shown = ", ".join(f"F::new({first}, {count}, &{types})" for first, count, types in found)
        print(f'    C::new(0x{token:04X}, "{name}", 0x{kind:X}, &[{shown}]),')
    print("];")


main()
