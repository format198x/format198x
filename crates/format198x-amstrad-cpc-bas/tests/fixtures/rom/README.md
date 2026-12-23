# Lines read by Locomotive BASIC

What the BASIC ROMs of a CPC 464 (version 1.0) and a CPC 6128 (version 1.1)
store and list for each line. `tests/rom.rs` checks this crate against them,
so the ROM, not our reading of it, decides.

| File | Holds |
|---|---|
| `*.bas` | The lines as typed |
| `*.hex` | Each stored line: its number, then its text in hex |
| `*.list` | What `LIST` prints |

`cases.bas` is written by hand, around the places the tokeniser changes state:
names that start with a keyword, spaces inside numbers, line numbers after
GOTO, strings left open, words only 1.1 has. `random.bas` is 400 lines of
keywords, scraps of keywords, symbols and numbers put together at random. Most
are not valid BASIC, but the machine stores them all the same. Edit the `.bas`
files only, and capture the others again.

## Capture

| | |
|---|---|
| CPC 464 ROM | SHA-256 `00960d9bf75b2b90856c970f1aa078e1e2aa028b2c104f1dded0262f5d37b15e` |
| CPC 6128 ROM | SHA-256 `31c3668c67bea027dab698ece233c9434d9324f9ba7dac84db58f400b6689562` |
| Processor | `emu198x-zilog-z80` 0.9.1 |
| Memory | MAME 0.289, `cpc464` and `cpc6128` |
| Captured | 2026-12-23 |

`snapshot.lua` boots each machine in MAME and saves its memory once BASIC is
ready. `capture.rs` then runs the ROM's own tokenising and listing routines on
that memory, one line at a time, and keeps what they leave behind. Nothing is
typed, so it does not test how BASIC reads a line from the keyboard. Neither
ROM is included here.
