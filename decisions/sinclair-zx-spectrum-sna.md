# Decision: what the Spectrum SNA crate reads, and who decides

**Status:** Active, binding for `format198x-sinclair-zx-spectrum-sna`.

**Date:** 2026-12-01.

## Authority

The `.sna` layout as the comp.sys.sinclair FAQ's emulator file formats
page describes it decides what a snapshot holds. The library's copy is
`spectrum-emulator-file-formats.txt` in
[`../../../reference/by-system/sinclair-zx-spectrum/`](../../../reference/by-system/sinclair-zx-spectrum/).

libspectrum 1.5.0, through Fuse's `snapdump`, is a witness. When it and
the format disagree, the format wins.

What the format says:

- A 48K snapshot is a 27-byte register block and 48K of RAM: 49,179 bytes.
  It has no PC field. The PC is pushed onto the stack, so a loader
  resumes with `RETN`.
- A 128K snapshot follows the same 49,179 bytes with the PC, the `$7FFD`
  byte, a TR-DOS flag and the RAM banks the first 48K did not hold, in
  ascending order. The third bank in the first 48K is always the paged
  one, so when that is bank 2 or 5 it is stored twice. The total is
  131,103 or 147,487 bytes.

## Judgement calls

**A damaged file is refused, not repaired.** A file shorter than 48K, or
longer but missing the 128K fields or banks, was already refused. From
0.2.0 (#160) so is a file with bytes after the snapshot, and one whose two
copies of a duplicated bank differ. `parse` used to read such files and
ignore the damage. This follows the rule the Z80 crate adopted in 0.3.0
(`sinclair-zx-spectrum-z80.md`).

**The PC of a 48K snapshot is read, not popped.** `Sna::pc` returns the
word at `SP`, and the stored `SP` is kept as it is. libspectrum pops the
word and lists `SP` two higher. A loader decides which it wants.

**A 48K snapshot whose `SP` is outside RAM still reads.** Its PC cannot be
recovered, so `pc()` returns `None`. libspectrum refuses the file. The
format does not say such a file is invalid, only that the push may have
written to ROM.

**Only IFF2 is kept**, the one interrupt flag the format stores. Other
bits of byte 19 are written back as zero. libspectrum sets IFF1 from the
same bit.

**The TR-DOS flag is kept as stored.** libspectrum ignores it.

**A 128K snapshot is not tied to a machine.** libspectrum loads one as a
Pentagon 128K, the machine the 128K extension came from. This crate
leaves the choice to the loader.

## The corpus

The TOSEC ZX Spectrum `[SNA]` folders, from every category
(TOSEC-v2023-06-10). The DATs list 296 archives, and all were copied and
unpacked to 296 distinct files. Each was read by this crate and by
`snapdump`, and written back and reread by this crate.

Compared for each snapshot this crate reads: everything `snapdump`
prints, line for line, apart from the file name. That covers every
register, the interrupt state, the border, the `$7FFD` byte and every RAM
bank's SHA-1. The expected listing follows libspectrum's own choices:
`SP` with the PC popped, a 128K snapshot as a Pentagon, and IFF1 equal to
IFF2.

Results: 293 agree in full, and 3 are refused by both readers. The three
are 87, 221 and 553 bytes, too short for a snapshot. No difference
between the readers needed accepting. Each compared field was shown
failing against a mutated crate, and two runs gave the same record. The
record itself is linked from `levels.toml`.

Not exercised by the corpus, so resting on unit tests alone:

- a 147,487-byte snapshot, with its duplicated bank. All 45 128K files are
  131,103 bytes;
- a 48K snapshot whose `SP` is outside RAM;
- bytes after a snapshot.

Not compared: the TR-DOS flag, which libspectrum ignores.

## Drift triggers

- **"Ignore bytes after the snapshot"**: the format fixes the length.
- **"Pop the PC in `parse`"**: the stored `SP` is what the file holds.
- **"Read a 128K snapshot as a Pentagon"**: that is libspectrum's
  choice, not the format's.
