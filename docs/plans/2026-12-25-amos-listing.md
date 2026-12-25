# List a saved AMOS program as text

**Status:** approved on 2026-12-25. Both parts are built in the crate; the
`list` command and the trial in AMOS itself are next.

`format198x-commodore-amiga-amos` splits a saved program into header, body and
banks. This plan is stage 2 of the
[native import proposal](https://github.com/lang198x/amos/tree/main/specifications/native-import):
read the body, and list it as AMOS would. Anything the crate cannot name stays
in place, and the listing says it is incomplete.

## The rules

All are in the publisher's released source, which is under the MIT licence:
`+Token.s` for the lister and token sizes, `+Verif.s` for procedures, `+Equ.s`
for special codes, `+Lib.s` and the extension libraries for the token tables.

- **A line** starts with its length in words and its indentation. Two-byte
  tokens follow, some with data after them, then a zero word.
- **A token's code is its offset in a table.** Operators have a table of their
  own. An extension token gives a slot number and an offset in that
  extension's table.
- **A procedure line** holds the procedure's length and flags. One flag means
  the inside is machine code, and another that it is locked, with its tokens
  scrambled. The length leads to its `End Proc` line in both cases.

## What real files do

On 2026-12-25 I tried these rules on the 616 different programs that the crate
can split. They hold 184,647 readable lines and 1,009,651 tokens.

- **Every line can be found.** Nine programs hold a machine-code procedure, and
  stepping over it by its length works in all nine. Nine programs have 2 to 16
  zero bytes after the last line.
- **AMOS Professional's table has every built-in token**, in files from Creator
  1.1 to Professional 2.00. That shows each code exists, not yet that an older
  edition gave it the same name.
- **13 lines end with a junk word instead of zero.** All are `End Proc` lines,
  in three programs. The line's length is still right.
- **250 programs use extensions.** The five extensions in the publisher's
  source (Music, Compact, Request, Compiler and IOPorts) cover every token in
  their slots. Slots 4, 7 and 9 have no table there.

| Programs | Listing |
|---|---|
| 586 | Every token has a name |
| 19 | Some extension tokens have no name |
| 11 | All named, except inside machine-code or locked procedures |

These figures come from a trial script, not from the crate. The files are not
ours to publish.

## What to build, in two releases

**1. Lines and tokens.** An iterator over the body gives each line's position,
indentation and tokens, and each token's code, data and position. It borrows
the input, so it needs no size limit. A machine-code or locked procedure is one
item that keeps its bytes. Damage gives an error with its position, and the
rest of the body is kept unread.

**2. The listing.** Each line becomes pieces of text, and each piece says which
bytes it came from, or that AMOS adds it, such as a space. Text from the file
stays as raw bytes, because Lang198x chooses the encoding. A token without a
name gives a piece with no text and marks the listing incomplete.

Then `lang198x-amos` gets a `list` command. It prints the listing, says on
standard error if it is incomplete, and exits with a code of its own.

## Choices

- **One built-in table, from AMOS Professional**, used for both header families.
- **Extension names are looked up by slot**, for the five extensions above. A
  slot does not prove which extension was installed, so the caller can turn
  this off or supply another table.
- **Locked procedures stay locked.** The source shows how to unscramble one, but
  its author chose to hide it. The listing says that it is there.
- **The tables are generated once from the publisher's source** and checked in,
  with its MIT notice.

## Tests

- Lines written by hand for every kind of token data, each kind of procedure,
  the junk `End Proc` word, trailing zeros, and every truncation.
- **AMOS's own lister as the reference.** `scripts/amos-lister.py` runs it on an
  emulated 68000. This covers every command, the spacing and the decimals.
- **AMOS itself, as a last check.** Type programs we write into AMOS
  Professional 2.00, save them both ways, and compare its text with ours.
  The same trial in Creator 1.1 and Easy AMOS checks the table for
  older editions. Until an edition has passed, its listings are unproven.
- A fuzz target checking that the pieces cover every byte once, in order.
- The 616 programs again, run locally with the crate, with only counts recorded.

## Left out

Bank contents, writing programs, and any claim that a listing will run. The
AMOS 3D table and those for slots 7 and 9 can follow when we hold a source.
