# The MSX cassette layout starts here

**Status:** Active, binding for `format198x-microsoft-msx-cassette`.

**Decided:** 2026-12-25.

Build198x is gaining MSX tapes, and needs the layout MSX BASIC uses on cassette.
New formats start in the project that will own them, so this one starts here,
with Build198x as its first consumer.

## What it owns

- The three kinds of file: BASIC programs, text and machine code.
- The `.cas` image, which holds a tape's bytes with a mark for each leader.
- The leader lengths, the wave lengths and the gap, for turning a tape into sound.

## What it leaves out

- **Reading sound.** Nothing needs it yet.
- **BASIC itself.** A program here is stored bytes. Turning a listing into them
  is another crate's work.
- **Machine limits.** Where a program can load depends on the machine and its
  memory, so Build198x checks it.
- **Other `.cas` formats.** The Dragon and Spectravideo use the same extension
  for layouts of their own.

## Judgement calls

- **The container and the files share a crate.** A `.cas` image adds only a sync
  mark to the bytes, and has no use without them.
- **A record names a file only if it is 16 to 24 bytes.** Old tapes often have a
  little noise after the name, which the ROM ignores. Text can start with the
  same ten bytes as a name record, but a text record is 256 bytes long.
- **A program's end is found from its lines, not its links or its zeros.** Links
  are addresses in the machine that saved it. A run of zeros can also be part of
  a stored number.
- **Each file is a result of its own**, so a bad one doesn't hide the others.
- **Data that holds the sync mark is refused** when writing an image, because it
  would be read back as two records. It can still be recorded as sound.
- **The leader lengths are the ROM's**, slightly below the standard's 16,000 and
  4,000 waves.

## Evidence

The layout is described in Sony's *MSX Technical Data Book* (1984). A Toshiba
HX-10's ROM saved one file of each kind in MAME. Those tapes are the fixtures,
and the crate writes the same bytes. The ROM also saved a program at 2400 baud,
which has the same bytes and gave that speed's leader lengths.

Sound made from those fixtures with this crate's timings loads through the same
ROM in MAME, with every byte correct, at both speeds. At 2400 baud it has to be
sampled at 48,000 Hz, where half a wave is exactly five samples. At 44,100 Hz the
ROM didn't find the file.

By hand, the reader ran over 1,700 `.cas` images from a private collection. Every
image was rewritten byte for byte. It read 4,721 files, and each one read back
the same after being rewritten. It refused 17: eleven are shorter than their
addresses say, four have addresses that make no sense, one has no contents and
one no end mark. On 55 tapes it found no files. Most of the ones looked at hold
only records in formats of their own. Those tapes don't run in CI, so the crate
starts at level 0.
