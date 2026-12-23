# Acorn DFS discs are their own crate

**Status:** Active, binding for `format198x-acorn-dfs`.

**Decided:** 2026-12-23.

`format198x-acorn-dfs` reads and writes the discs a BBC Micro's Acorn DFS uses.
Its first consumer is Build198x, which will use it to make a disc that starts a
program with SHIFT and BREAK.

It shares nothing with `format198x-acorn-adfs`. The two filing systems came from
the same company, but their catalogues, sector counts and densities all differ.

## What it owns

- The catalogue: title, boot option, and up to 31 files with their addresses,
  lengths, locks and places.
- `.ssd` and `.dsd` images, and splitting or joining a disc's two sides.

## What it leaves out

- **Changing a disc in place.** A caller reads a side, changes its files and
  writes it again, which also packs them.
- **Other makers' catalogues**, such as Watford Electronics' for 62 files. Each
  would be its own decision. Such a disc reads as its first 31 files.
- **What belongs on a disc.** Where a program may load, and what `!BOOT` holds,
  depend on the machine, so the consumer decides them.

## Judgement calls

- **The writer refuses only what the catalogue can't hold**, and two files with
  the same name. The DFS treats `#`, `*`, `.` and `:` specially in commands, but
  real discs have files called `Arc3.0` and titles coloured with teletext
  control codes.
- **Any sector count from 2 to 1023 is accepted.** Real images give odd ones,
  such as 702.
- **A file that isn't all there is an error**, and its side doesn't read. A few of the
  6,509 sides below are refused for this.
- **Images may stop after the last file.** Many do.

## Evidence

- Colin Pharo, *The Advanced Disk User Guide for the BBC Microcomputer*,
  sections 4.1.1 and 4.1.2; *New Advanced User Guide* (1987), section 16.3.3.
- A disc written by Acorn's 1770 DFS ROM in MAME, in `tests/fixtures`. The crate
  writes the same catalogue, byte for byte.
- All 5,941 images in TOSEC's BBC Micro SSD and DSD sets, 6,509 sides, run by
  hand on the date above. 6,479 read, and 6,445 of those write and read back the
  same. The other 34 have names or duplicate files the writer refuses, or files
  that overlap. The 30 that don't read have a file that runs past the end of the
  side or image, or no valid catalogue.
