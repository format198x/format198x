# The reader for saved Blitz Basic 2 programs starts here

**Status:** Active, binding for `format198x-commodore-amiga-blitz`.

**Decided:** 2026-12-28.

Blitz Basic 2 saves a program with a number in place of each command. Lang198x checks
Blitz source and needs to open those files, but it owns languages, not file formats.
The reader starts here, with Lang198x's `lang198x-blitz` as its first consumer. Lang198x's
[plan](https://github.com/lang198x/lang198x/blob/main/docs/plans/blitz-basic-2.md) has
the reasons for the whole piece of work.

## What it owns

- Where each line and each command is in the file.
- The table of commands: number, name, and the types of value in the library file.
- The listing that they make.

## What it leaves out

- **The meaning of the program.** Lang198x parses the listing.
- **Writing a program,** and turning text back into numbers.
- **The `.xtra` file** that the editor saves beside a program.

## Judgement calls

- **Any bytes make a program.** The file has no mark, and the editor accepts anything.
  A program saved as plain text reads as one without commands.
- **A line ends at a zero byte or a newline,** as in the editor's `readline`. The second
  byte of a command is never the end of a line. `MouseWait` is `$800A`, and a reader that
  looks for newlines first would cut it in two.
- **Every byte from `$80` starts a command,** even in a comment or a string, as in the
  editor's `detok`. The editor clears that bit from what is typed, so its own files have
  no accented letters.
- **Tabs are kept.** The editor turns them into spaces when it loads a program.
- **A number without a name is shown as a number,** such as `?$9B01?`. The editor shows
  `?????`, which does not say what is missing.
- **The caller names the version.** Version 2.10, from 1995, is the only one so far. It is
  the last full release that we have.

## The table

`scripts/blitz-commands.py` reads the table from three files on disk 1 of Blitz Basic
2.10: the compiler, `acidlibs` and `deflibs`. It checks that they are the files that we
used.

Blitz Basic 2 was sold commercially, and we have found no licence for it. The table has
each command's number, kind, name and types of value. We took no code and none of the
lines of help. The files are not in this repository, so CI cannot make the table again.

AmiBlitz 3's table is licensed to us, but it is not a substitute. It has another name for
178 of the 1,611 library commands, and none for 47.

## Evidence

The layout is from the released source of Blitz Basic 2.15 (Mark Sibly and Simon
Armstrong, [nitrologic/blitz2](https://github.com/nitrologic/blitz2) at `06bed90`):
`readline`, `detok` and `findtoke` in `src215/ted.s`. It states no licence. We read it for
facts and copied nothing.

On 2026-12-28 we ran Blitz Basic 2.10 in Emu198x, on an A1200. We gave its editor a
program with each of the 1,821 commands on a line of its own, and had it print the
program to a file. Every name was the same as ours. A command that neither of us can name
was the only difference, as described above.

The same day the crate read all 239 saved programs in that repository, which have 72,885
lines and 60,248 commands. Turning our names back into numbers gave the same bytes for
every file. It has names for all but 216 of the commands. Those are in 21 programs, and
most seem to belong to libraries from other people.
