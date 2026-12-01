# Decision: how the TZX crate frames a tape, and who decides

**Status:** Active, binding for `format198x-tzx`.

**Date:** 2026-12-01.

## Authority

The TZX specification decides how a file is framed. TZX was defined by
its specification rather than by a period machine, so there is no ROM to
appeal to. The current revision is 1.20. It and 1.13, which still
describes the blocks 1.20 deprecates, are held in
[`../../../reference/by-system/sinclair-zx-spectrum/`](../../../reference/by-system/sinclair-zx-spectrum/).

libspectrum 1.5.0, through Fuse's `tzxlist`, is a witness. When it and
the specification disagree, the specification wins.

This crate frames blocks and keeps their bytes. It does not play them, so
what a block's fields mean on tape is a player's question, not this
record's.

What the specification says:

- A file starts with `ZXTape!`, `$1A`, and a major and minor version.
  A reader "must be able to handle files of at least its major version
  number", and must handle a later minor version, "even if it cannot
  handle *all* the data in the file".
- Each block is an ID byte and a body. Each block's entry gives a length
  formula for its body.
- Every block added after 1.00 starts with a 32-bit length of the rest of
  its body, the **extension rule**, so a reader that does not know the
  block can step over it.

## Judgement calls

**A block with an ID that 1.20 does not define is framed by the
extension rule.** It is kept as a block, and writes back as it was read.
This is how the specification expects a 1.x reader to handle a later
minor version. libspectrum instead refuses any block it has no reader
for. That includes `$16`, `$17`, `$18`, `$26`, `$27`, `$34` and `$40`,
which the specification does define.

**`$2A` is four bytes and `$2B` is five, whatever their length fields
say.** The specification gives them the fixed lengths 04 and 05, and
says their fields hold 0 and 1. One TOSEC tape has a `$2A` whose field
holds 4. Read by the field, it would swallow the start of the next
block. libspectrum also reads both as fixed.

**`$16` and `$17` are framed by the extension rule, not by their
formula.** The specification gives these deprecated C64 blocks the length
`[00,01,02,03]`, which counts the length field itself. But it calls the
field the extension rule's, which does not count itself. The one TOSEC
tape with `$16` blocks follows the rule: each block's own data length,
read from inside the block, comes to the field's value plus four. Read by
the formula, the blocks do not chain.

**A file is read whatever version it declares.** The specification lets a
reader refuse a major version it does not know, and this crate used to.
But eleven TOSEC tapes declare 10.1 (the bytes `0A 01`, probably 1.10
with its bytes swapped) and are otherwise ordinary 1.x tapes, which
libspectrum reads and Fuse plays. A refusal protects against a TZX 2.0
that does not exist, and costs real tapes. So `decode` reads every file,
frames its blocks by the 1.x rules, and keeps the declared version in
`Tzx::version` for a caller that wants to judge it (#156).

**A concatenation block (`$5A`) is a block.** It is what joining two TZX
files together leaves behind, and writing a tape back must keep it.
libspectrum skips it.

**Bits in the last byte are kept as stored.** libspectrum reads a count
of 0 as "the byte before is the last, with all 8 bits" and lists a count
above 8 as 8. That is a player's reading of an out-of-range value, and
this crate keeps the byte.

**A block's length is read from where the formula says, not checked
against its contents.** libspectrum reads some blocks by their contents,
such as the strings in `$32` and the symbol tables in `$19`. On every
tape in the corpus the two readings land on the same next block.

**Identification is by content alone.** A file that does not start with
the TZX signature is refused. libspectrum unpacks compressed files first,
so it reads the one ZIP archive in the corpus that is named `.tzx`.

## The corpus

The TOSEC ZX Spectrum `[TZX]` folders, from every category
(TOSEC-v2023-06-10; Books v2021-01-15). The DATs list 29,566 archives,
all present on the disk they are stored on. Seven of them could not be
read from it. Unpacked, the other 29,559 hold 29,533 distinct tapes. Each
was read by this crate and by `tzxlist`, and written back by this crate.

Compared for each tape:

- the block IDs, in order;
- everything `tzxlist` prints for each block, byte for byte, except the
  block's type name and playing time. That covers every timing, length,
  pause, count, offset and level; each `$10` header's fields and
  checksum; both `$19` symbol tables and its pilot repeats; and every
  text, archive entry, select choice and hardware entry;
- byte-for-byte write-back.

Every disagreement has a mechanism named above. Each compared field was
shown failing against a mutated crate, and two runs gave the same record.
The record itself is linked from `levels.toml`.

Not compared:

- the blocks libspectrum has no reader for (`$16`, `$17`, `$18`, `$26`,
  `$27`, `$34`, `$40`) beyond their framing and write-back. The corpus
  holds four `$16`, five `$18`, three `$26` and one `$27`; none of the
  others.
- data bytes, `$19` data streams and `$35` bodies, which `tzxlist` does
  not print. Write-back covers them against the file itself.
- how long each block plays for, which is libspectrum's model of playback.
- Amstrad CPC `.cdt` tapes. The bytes are the same format, but this corpus
  is Spectrum's.

## Drift triggers

- **"Refuse a block ID we don't know"**: the specification requires a 1.x
  reader to step over it, and real tapes use blocks newer than 1.13.
- **"Read `$2A` or `$2B` by its length field"**: a tape in the corpus
  holds a wrong value there.
- **"Follow the `$16`/`$17` formula"**: the only real example contradicts
  it.
- **"Refuse a version we don't know"**: real tapes declare versions that
  do not exist. Keep the version for the caller instead.
- **"libspectrum reads this file, so we should too"**: check first whether
  it reads it as TZX. It unpacks a ZIP archive first, which this crate
  does not.
