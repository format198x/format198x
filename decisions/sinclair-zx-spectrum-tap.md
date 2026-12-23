# Decision: what the Spectrum TAP crate keeps, and who decides

**Status:** Active, binding for `format198x-sinclair-zx-spectrum-tap`.

**Date:** 2026-12-01.

## Period authority

The 48K ROM's tape loader decides what a block means, under
[`format-maturity-levels.md`](format-maturity-levels.md). The source is Ian
Logan and Frank O'Hara's *The Complete Spectrum ROM Disassembly* (Melbourne House, 1983).
libspectrum 1.5.0, through Fuse's `tzxlist` and `tapeconv`, is a witness.
When it and the ROM disagree, the ROM wins.

What the ROM says:

- **`LD-BYTES` (0556)** compares the first byte on tape with the flag its
  caller passed in A, and returns at once if they differ. It then reads
  the DE payload bytes its caller asked for and one byte more. It succeeds
  only when the XOR of every byte it read, the flag included, is zero.
- **`LD-LOOK-H` (0767)** loads a header by calling `LD-BYTES` for 17 bytes
  with flag `$00`. At `LD-TYPE` (078A) it skips a header whose type byte
  is 4 or more as "nonsense" and looks for the next one.

## Judgement calls

**The parity byte is the block's last byte.** The ROM never sees a TAP
block's length. It reads as many bytes as its caller asks for, plus one.
TAP stores no such count, so this crate takes the last byte of each block
as the parity. That agrees with the ROM whenever the caller asks for the
block's own payload length. That is what `LOAD` does, since it takes the
length from the header. `parity_ok()` is the ROM's check on that
assumption.

**A block that is a flag alone keeps no parity byte.** It decodes as
`Parity::Missing` and writes back as one byte. The ROM cannot load it,
because it waits for a byte that never comes, so `parity_ok()` is false.
Some real tapes carry such blocks, and a format crate keeps what the tape
holds (#147). `tzxlist` judges these blocks differently: it XORs no bytes
and compares the result with the flag, so it passes a one-byte `$00` block.
The corpus check compares with `tzxlist`'s own rule, and this record gives
the ROM's.

**A zero-length entry is skipped.** It holds no flag, so the ROM can find
nothing in it. libspectrum keeps it as an empty block, and gives it the
one-second pause it gives every TAP block. TAP itself stores no pauses.
Writing a decoded tape back drops such entries.

**Any flag byte is a block.** `LD-BYTES` compares the tape's first byte
with whatever flag its caller passes. Machine-code loaders pass values
other than `$00` and `$FF`, so a block with another flag is not damage.

**A header with type 4 or more is still a block.** `decode` keeps it, and
`Header::from_payload` refuses it with `DecodeError::HeaderKind`. That
matches `LD-TYPE`, which skips such a header.

**Identification is by content alone.** This crate reads any bytes it is
given as TAP. libspectrum scores a file's name and its first bytes, so it
can take a `.tap` file for another format:

- a TAP file whose bytes 8 to 11 are `$FF`, not starting `13 00 00`, looks
  like Warajevo's unrelated TAP format to libspectrum;
- a Warajevo file named `.tap` is read as Warajevo;
- a file that starts `ZXTape!` is read as TZX.

None of these files gets a witness here. This crate's refusal of a real
Warajevo or TZX file is correct.

**A header name is bytes, not text.** `Header::name` holds one `char` per
byte, with the same number. Reading names as UTF-8 damaged any byte above
`$7F`, where the Spectrum has graphics and BASIC keywords (#247). Mapping them
to the Unicode characters they look like was not chosen: keywords are several
letters long, so names would no longer be ten characters. Only spaces are
trimmed.

**A block the length field cannot describe is refused.** `encode` used to
write the length cut to 16 bits, which made a corrupt file with no error
(#248). A second function that checks was not chosen, because the unchecked one
would stay the obvious one to call.

## The corpus

The TOSEC ZX Spectrum `[TAP]` folders, from every category
(TOSEC-v2023-06-10; Compilations Mixed v2018-03-24). The DATs list 31,080
archives, and the local set holds 31,079 of them. Three of those could not
be read from the disk they are stored on. Unpacked, the other 31,076 hold
31,064 distinct tapes. Each was read by this crate and by
`tzxlist`, and written back by this crate.

Compared for each tape:

- the block count;
- each block's length and parity verdict;
- all 17 bytes of each header;
- byte-for-byte write-back, less any zero-length entries.

Every disagreement has a mechanism named above. Each compared field was
shown failing against a mutated crate, and two runs gave the same record.
The record itself is linked from `levels.toml`.

Not compared:

- the flag byte of a block that is not a header (`tzxlist` does not print
  it);
- libspectrum's view of payload bytes outside headers. Write-back covers
  those against the file itself.
- the ROM loading the tapes in an emulator.

## Drift triggers

- **"Recompute the parity of a decoded block"**: a damaged tape would turn
  into a good one. Keep `Parity::Stored`.
- **"Give a flag-only block a parity byte"**: an emulator would play a byte
  the tape does not have.
- **"Treat a flag other than `$00` or `$FF` as corrupt"**: custom loaders
  use them.
- **"libspectrum reads this file, so we should too"**: check first that
  libspectrum took it as TAP.
