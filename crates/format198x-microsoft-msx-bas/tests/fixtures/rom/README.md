# Lines read by MSX BASIC

What the BASIC ROM of a Toshiba HX-10 stores and lists for each line.
`tests/rom.rs` checks this crate against them, so the ROM, not our reading of
it, decides.

| File | Holds |
|---|---|
| `*.bas` | The lines as typed |
| `*.hex` | Each stored line: its number, then its text in hex, or the number of the error it stops with |
| `*.list` | What `LIST` prints |

`cases.bas` is written by hand, around the places the tokeniser changes state:
keywords inside names, spaces inside numbers, line numbers after GOTO, strings
left open. `random.bas` is 400 lines of keywords, scraps of keywords, symbols
and numbers put together at random. Most are not valid BASIC, but the machine
stores them all the same. Edit the `.bas` files only, and capture the others
again.

## Capture

| | |
|---|---|
| HX-10 ROM | SHA-256 `bbc474afbf3a0a9f8f3ed7ed59a86fa526c3a21487ffa211636c4082a9e61bd5` |
| Processor | `emu198x-zilog-z80` 0.9.4 |
| Memory | MAME 0.289, `hx10` |
| Captured | 2026-12-25 |

`snapshot.lua` boots the machine in MAME and saves its memory once BASIC is
ready. `capture.rs` then runs the ROM's own tokenising and listing routines on
that memory, one line at a time, and keeps what they leave behind. Nothing is
typed, so it does not test how BASIC reads a line from the keyboard. The ROM is
not included here.
