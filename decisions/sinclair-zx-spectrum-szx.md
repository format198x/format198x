# Decision: what the Spectrum SZX crate reads, and who decides

**Status:** Active, binding for `format198x-sinclair-zx-spectrum-szx`.

**Date:** 2026-12-01.

## Authority

Spectaculator's zx-state specification, version 1.5, decides what a file
holds. It is Jonathan Needle's definition of the format, which Fuse,
SpecEmu and ZX Spin also write. The library's copy is `zx-state-1.5.txt`
in
[`../../../reference/by-system/sinclair-zx-spectrum/`](../../../reference/by-system/sinclair-zx-spectrum/).

libspectrum 1.5.0, through Fuse's `snapdump`, is a witness. When it and
the specification disagree, the specification wins.

What the specification says:

- A file is an 8-byte header (`ZXST`, a major and minor version, a
  machine id and flags), then blocks. Each block is a 4-character id, a
  32-bit length and that many bytes.
- `ZXSTZ80REGS` (`Z80R`) and `ZXSTSPECREGS` (`SPCR`) come before the other
  blocks, which may follow in any order. A reader skips a block it does not
  know.
- `Z80R` stores AF as F then A, the order of the Z80's own register pair in
  memory. `ZXSTZF_FSET` was added to its flags in version 1.5 and `MEMPTR`
  in 1.4.

## Judgement calls

**The file is a lossless container.** `parse` keeps every block as
stored, in order, including blocks this crate does not know, and `encode`
writes them back byte for byte. That is the specification's own rule for
blocks a reader does not know.

**Four blocks are read; the rest are kept.** Views read `Z80R`, `SPCR`,
`RAMP` and `AY\0\0`: the machine's core state. The other blocks
(keyboard, joystick, Interface 1, +D, Beta 128, Multiface, printer, tape
and more) are the caller's to read, from the bytes this crate keeps.

**`Z80R`, `SPCR` and `AY\0\0` must be their fixed sizes**: 37, 8 and
18 bytes. The specification gives each block the same size in every
version ("the size of the block is unchanged"), and libspectrum refuses
any other size. A block of the wrong size gives `ChunkLength`, as the Z80
and SNA crates refuse damage (0.2.0). Before that, the crate read a
`Z80R` of 29 to 36 bytes with no timing, a leniency it brought from
Emu198x on the belief that version 1.0 files could stop early. It also
read a longer `SPCR` or `AY` block and ignored the extra bytes. No TOSEC
file is affected.

**A and F are read where the specification puts them.** libspectrum 0.5.0
and earlier wrote them the other way round, and later libspectrum swaps
them back when the `CRTR` block names such a version. This crate reads the
bytes as the specification lays them out. The `CRTR` block is there for a
caller who wants to correct such files. Two TOSEC files were written by
Fuse with libspectrum 0.5.0.1.

**A compressed RAM page must inflate to 16K**, using the family's own
`format198x-deflate`. Bytes after the zlib stream are ignored, as zlib's
own reader ignores them.

**The machine id is kept as stored.** This crate does not name machines.
libspectrum names the 17 it knows and refuses any other.

## The corpus

The TOSEC ZX Spectrum `[SZX]` folders, from every category
(TOSEC-v2023-06-10). The DATs list 61 archives, and all were copied and
unpacked to 61 distinct snapshots: 31 48K, 19 128K, 5 +2, 5 Pentagon and
one +3, of specification versions 1.1 to 1.5, written by Spectaculator,
SpecEmu, Fuse and ZX Spin. Each was read by this crate and by `snapdump`,
and written back by this crate.

Compared for each snapshot, in `snapdump`'s order: the machine, every
register, IFF1 and IFF2, the interrupt mode, `MEMPTR`, the halted and
last-instruction flags, the T-state count, the border with the last `$FE`
write, `$7FFD`, `$1FFD`, every RAM page's SHA-1 and the AY registers. The
expected lines follow libspectrum where the specification leaves it a
choice: a field a block's version predates keeps libspectrum's default,
and `$1FFD` is listed only for the machines that have it. Each snapshot
must also write back byte for byte, which covers every block this crate
keeps without reading.

Results: 59 agree, and 2, written by libspectrum 0.5.0.1, agree once A
and F are swapped. Each compared field was shown failing against a
mutated crate, and two runs gave the same record. The record itself is
linked from `levels.toml`.

Not compared:

- what the other blocks mean, beyond their write-back;
- the peripherals and joysticks `snapdump` lists from them;
- libspectrum's model of a running machine, such as late timings.

## Drift triggers

- **"Drop a block we don't read"**: the file must write back as it was.
- **"Swap A and F for every file"**: only libspectrum 0.5.0 and earlier
  wrote them reversed.
- **"Version 1.0 allows a 29-byte `Z80R`"**: the specification says
  otherwise, and so does libspectrum. Find a real file before reopening it.
