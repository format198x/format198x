# Decision: the Amiga ADF library's design and constraints

**Status:** Active, binding for `format198x-commodore-amiga-adf`.

**Date:** 2026-07-10. Moved here from Build198x on 2026-08-28, when this
workspace gained a decisions layer.

## Why the crate is written from scratch

The Rust ADF-write ecosystem stops short. `adflib`'s create is unimplemented,
`fstool` is a heavy multi-format dependency, and `gadf` — which does precisely
this job — is Go. A bounded from-scratch writer is a few hundred lines against a
fully documented format, and it is the only path that guarantees determinism.

Layout was taken as ground truth from a known-good disk and cross-checked against
ADFlib and gadf, per the evidence rule in [`../AGENTS.md`](../AGENTS.md): prefer a
round-trip against a real image over a restatement of a secondary source.

## Period authority

Added 2026-11-30 under
[`format-maturity-levels.md`](format-maturity-levels.md): Commodore's own
software and disks decide what a correct ADF is. That means AmigaDOS's
filesystem in Kickstart, Workbench's `Format` and `Install`, and the disks
Commodore shipped, read from the TOSEC-verified Workbench 1.2 to 3.1 sets.
Modern tools, xdftool and ADFlib among them, are witnesses. They catch
mistakes, but when they disagree with Commodore, Commodore wins.

The judgement calls this has settled so far:

- The HD boot block's root pointer stays 880, as `Install` writes it (#82).
- Bitmap padding past the last block is sound free or clear: 1.x `Format`
  leaves it clear, and 2.04 and later mark it free (#109; "Native bitmap
  slack" below).
- International volumes, as every Workbench 3.0 disk is, are read (#113;
  "Scope" below).
- 1.x `Format`'s sector filler in an uninstalled boot block is not a broken
  bootstrap (#115).

## Constraints that bind

**Deterministic output.** Dates are zeroed and images are byte-stable across
runs. `xdftool` stamps creation dates, so its output is not reproducible; a
committed `.adf` deliverable built by this crate is.

**Panic-free on malformed input.** Every block pointer is range-checked and every
chain loop-bounded, so a corrupt image yields `Error::Corrupt` rather than a
crash. A format crate is a parser for hostile bytes; treat every pointer in the
image as attacker-controlled.

**Protection bits are `0x00`.** The RWED bits are **active-low**, so `0x0d`
revokes read and the CLI cannot `LoadSeg` the file. KS1.3 never enforced this,
which is exactly why a wrong value can sit unnoticed and look cosmetic — the
disks boot. KS2.04 reports `file is read protected`. `0x00` is a normal
readable/executable file and makes OFS disks portable to KS2.0+ as well as
KS1.3.

**FFS floppies boot only on KS2.0+.** The 1.3 ROM's floppy filesystem is
OFS-only. FFS is a general-tool capability, not a default.

**Correct for any input within the disk shape.** Data-pointer overflow beyond a
header's 72 slots chains into `T_LIST` extension blocks, and a program too large
for the disk is a typed error rather than a corrupt image. Directory inserts
chain through `hash_chain` on a slot collision instead of clobbering, so any set
of names is correct. Header checksums are deferred until after all inserts,
because an insert can set a header's `hash_chain`.

**Validation is functional, not a byte-compare.** The bar is that a mastered
`.adf` boots in emu198x-amiga to the same verified screenshot. A structural
read-back is a useful secondary check. A byte-compare against `xdftool` is
meaningless because it stamps dates.

## Native bitmap slack

Accepted 2026-10-22 for issue #69. Read-side verification accepts nonzero whole
words after the allocation map. Real-block ownership and the checksum over the
entire bitmap block remain checked. The deterministic writer continues to zero
unused words and padding bits.

Amended 2026-11-30 for issue #109: the padding bits in the final allocation
word, which stand for blocks past the end of the disk, are no longer checked
either way. The 2026-10-22 record required them clear. Commodore's own disks
show both states. On the TOSEC Workbench sets, 1.2 and 1.3 leave them clear.
Every 2.04, 2.05, 3.0 and 3.1 disk marks them free, OFS and FFS alike, as
xdftool does. Requiring them clear made `check` and `verify` reject every
Workbench 2.x and 3.1 disk. `Problem::BitmapTailFree` is never reported; the
variant stays until the next breaking release.

This refines issue #7's requirement to validate unused tail bits: nothing past
the last real block is a fault, because the ROM's own filesystem writes it
both ways.
The reason is [independent native Easy AMOS Save evidence](https://github.com/lang198x/amos/blob/52909f1/corpus/editions/save-load/easy/reference-save.md):
FS-UAE and Emu198x produce the same complete bitmap, with correct real allocation
and checksum but nonzero whole words beyond the map. The filename difference
and scope limits are explicit in that report. Native media remain private;
regressions use synthetic bytes. Do not normalise original media to satisfy our
writer's canonical padding.

## The OFS structures a writer must emit

An 880K DD image is 1760 × 512 = 901,120 bytes.

- **Boot block** (sectors 0–1, 1024 B): `DOS\0` + the fixed 1.x boot code + boot
  checksum. The boot code is a constant blob — embed it, don't author it.
- **Root block** (sector 880): volume name, 72-slot hash table, bitmap
  pointer(s), dates, block checksum.
- **Bitmap block**: free/used sector map; one block suffices for DD.
- **Dir header**: like a file header, sec_type 2, with its own 72-slot table.
- **File headers**: name hashed into the parent's table, size, protection bits,
  data-block list, checksum.
- **OFS data blocks**: 24-byte header (type / header-key / seq / data-size /
  next / checksum) + up to 488 B of data, chained per file.

Plus the AmigaDOS filename hash and the OFS block checksum, both small and fully
specified.

**FFS (`DOS\1`)** shares the volume structure exactly. Its data blocks are raw
512-byte sectors with no per-block header or chain, navigated entirely by the
header and extension pointer tables.

## Scope

Out, each its own later scope: the Dir-Cache and long-name variants (`DOS\4`
to `DOS\7`), multi-disk sets, copy protection, and
custom bootblocks or trackloaders. An unsupported DOS type is reported as
`Error::UnsupportedFilesystem`, never as corruption.

The [HDF crate](commodore-amiga-hdf.md) owns the hard-disk RDB layout.
Both crates use the bounded block writer in
`format198x-commodore-amiga-dos`. ADF owns floppy geometry and boot code.

Amended 2026-11-30 for issue #113: reading International volumes (`DOS\2`,
`DOS\3`) moved in. Every Commodore Workbench 3.0 disk is `DOS\3`, and
rejecting them as corrupt was the larger fault. International mode shares
the OFS/FFS block layout; only name matching changes, folding the Latin-1
letters `0xE0`–`0xFE` except `0xF7`, as amitools does. The writer still makes
only `DOS\0` and `DOS\1`.

Amended 2026-12-23 for issue #267: 82-cylinder double-density images (923,648
bytes) moved in. All 21 in a sample of magazine disks hold an ordinary
80-cylinder volume, with the root at block 880 and the last two cylinders
outside the filesystem. So the geometry keeps the physical 82 cylinders, and
`Geometry::volume` gives the 80 that the filesystem covers. Other cylinder
counts did not turn up and are still refused.

## Drift triggers

- **"Copy the protection bits from a working disk"** — a wrong value boots fine
  on KS1.3. Verify on KS2.04, where the bits are enforced.
- **"Byte-compare against xdftool to check correctness"** — it stamps dates.
  Boot it instead.
- **"Trust a block pointer from the image"** — range-check it. A corrupt image
  must not panic a consumer.
- **"Default to FFS because it is the better filesystem"** — it does not boot on
  KS1.3.
