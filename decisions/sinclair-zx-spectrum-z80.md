# Decision: what the Spectrum Z80 crate reads, and who decides

**Status:** Active, binding for `format198x-sinclair-zx-spectrum-z80`.

**Date:** 2026-12-01.

## Authority

Gerton Lunter's Z80 emulator defined the `.z80` format, and its file
layout decides what a snapshot holds. The library's copy is the
comp.sys.sinclair FAQ's description of it,
`z80-snapshot-format.txt` in
[`../../../reference/by-system/sinclair-zx-spectrum/`](../../../reference/by-system/sinclair-zx-spectrum/).
It covers versions 1 to 3, notes where Z80 3.00–3.04's own documentation
was wrong, and lists the hardware modes other emulators added. Lunter's
own documentation ships inside his DOS installer and is not extracted.

libspectrum 1.5.0, through Fuse's `snapdump`, is a witness. When it and
the format disagree, the format wins.

What the format says:

- Version 1 has a 30-byte header and one 48K image, compressed when bit
  5 of byte 12 is set, and then ended by `00 ED ED 00`. A byte 12 of
  `$FF` "has to be regarded as being 1".
- Versions 2 and 3 set the PC at byte 6 to zero, then give an extension
  length: 23 for version 2, 54 or 55 for version 3. Memory follows as
  blocks, each a length (`$FFFF` for 16K stored as it is), a page number
  and the data of one 16K page.
- The hardware mode at byte 34 means different machines in versions 2
  and 3 for modes 3 to 6. Bit 7 of byte 37 makes a 48K a 16K, a 128K a
  +2 and a +3 a +2A.
- Pages are numbered 0 to 11, and a Scorpion's 16 RAM pages are 3 to 18.

## Judgement calls

**A damaged file is refused, not repaired.** `parse` used to pad memory a
file did not hold with zeros and drop a block cut off by the end of the
file. An emulator loading the result would crash with nothing to say why.
It now refuses, with a typed error for each kind of damage (#157):

- an extension length other than 23, 54 or 55;
- a compressed version 1 image with no end marker, a version 1 image that
  is not exactly 48K, and bytes after the image;
- a memory block cut short, a block that does not decompress to exactly
  16K, a page numbered above 18, and a page stored twice.

The alternative was to read such files and report what was repaired.
Refusing matches Fuse, and costs six TOSEC files that were nearly whole:
two version 1 images with no end marker but a full 48K, three version 1
images within 173 bytes of 48K, and one page 251 bytes short of 16K.

**The end marker must start a code.** The first `00 ED ED 00` that is
not inside an `ED ED count value` run ends a version 1 image. libspectrum
takes the first one anywhere in the bytes. The two differ only for a run
of length 0, which no writer produces.

**Page 0 reads.** The format names it, as the 48K ROM. libspectrum
refuses a file that holds it. Two TOSEC files do.

**A byte 12 of `$FF` reads as 1**, as the format says. libspectrum reads
it as stored: a border of 7 and, in version 1, compressed memory. In the
16 TOSEC files with it, all version 2 or 3, the two readings differ only
in the border.

**The hardware mode is read, not policed.** `machine()` and `interface()`
apply the table for the snapshot's version and the "modify hardware" bit.
A mode no emulator defined is `Machine::Unknown`, and the Didaktik
Kompakt (mode 11) is named. libspectrum refuses both. This crate does not
read the M.G.T. type at byte 83 either. libspectrum refuses a type other
than 0, 1 or 16, and four TOSEC files have 17.

**SLT data is read, and kept as stored.** SLT, Damien Burke's "super level
loader", appends a multi-load game's levels to a version 2 or 3 snapshot:
three zero bytes, `SLT`, a table of typed entries, then their data
(`spectrum-emulator-file-formats.txt`). `parse` keeps every block's type,
identifier and data as stored, in table order, so the file writes back
(0.4.0). The format says only types 0 (end) and 1 (level data) exist and
that a reader should ignore others; this crate keeps them. libspectrum
also knows type 3, a loading screen, and refuses any other type, a level
numbered 256 or above, and a level or screen stored twice. The SLT data
must end the file; a table or block cut short is refused. 0.3.0 had read
the SLT signature as a broken memory block and refused the whole file.

**Extension bytes are kept as stored.** The joystick, the T-state counter,
the paging ports, the AY registers and the rest are the caller's to read.
This crate decides only what it must to read the file: the version, the
hardware table and the memory.

## The corpus

The TOSEC ZX Spectrum `[Z80]` folders, from every category
(TOSEC-v2023-06-10). The DATs list 13,730 archives, all present on the
disk they are stored on. 1,352 of them, all in Games, could not be read
from it: every read failed, in runs of neighbouring names. The other
12,378 hold 12,378 distinct snapshots. Each was read by this crate and by
`snapdump`, and written back and reread by this crate.

Compared for each snapshot this crate reads: everything `snapdump`
prints, line for line, apart from the file name. That covers the machine
and its peripherals, every register, the interrupt state, the border, the
T-state counter, the `$7FFD`, `$1FFD` and Timex ports, the AY registers,
the joystick and every memory page's SHA-1. The expected listing follows
libspectrum where the format leaves it a choice, such as which RAM page a
48K's page 8 becomes. Each snapshot must also write and reread unchanged,
compressed and not.

The TOSEC `[SLT]` set (Games only, TOSEC-v2023-06-10): the DAT lists 69
archives, and all 69 were copied and unpacked to 69 distinct snapshots,
with 716 levels and 2 loading screens between them. They were compared
the same way, with `snapdump`'s SLT section too: the loading screen's
level and SHA-1, and each level's expanded size and SHA-1. 68 agree in
full, and the other has a byte 12 of `$FF` and differs only in the border.

Every disagreement has a mechanism named above or in the test. Each
compared field was shown failing against a mutated crate, and two runs
gave the same record. The record itself is linked from `levels.toml`.

Not compared:

- the 1,352 snapshots the disk would not give up;
- the interface ROM pages, where libspectrum keeps page 1 only for an
  Interface 1 or a +D, and no other ROM page;
- libspectrum's own model of a running machine, such as MEMPTR or late
  timings, which a `.z80` does not store.

## Drift triggers

- **"Refuse what follows the memory blocks"**: SLT data belongs there.

- **"Pad a short page so the file still loads"**: the zeros are memory the
  file never held. Refuse it.
- **"Guess the version from an odd extension length"**: the one TOSEC
  file with length 21 was read as version 3 and named the wrong machine.
- **"Refuse page 0 because libspectrum does"**: the format defines it.
- **"libspectrum reads this file, so we should too"**: check first whether
  it reads byte 12 as stored, or keeps a page that came out short.
