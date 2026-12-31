# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Renamed on 2026-08-26.** This crate's 0.1.0-0.2.2 releases were published as
> `format-commodore-amiga-adf`, and a final version may still appear under that
> name pointing here. Every entry below that point was released under the
> old name, and its links point at tags that still carry it — they are left
> as they were so they keep resolving. The version numbering continues
> unbroken across the rename.

## [Unreleased]

## [0.3.15](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.14...format198x-commodore-amiga-adf-v0.3.15) - 2026-12-31

### Added

- *(commodore-amiga-adf)* read extended ADFs and their raw tracks

### Added

- `ExtendedAdf` reads UAE's extended ADF images, `UAE-1ADF` and the older
  `UAE--ADF`: AmigaDOS tracks as sectors, and raw tracks as MFM bits with their
  own length. It is read-only, and refuses high-density images and raw tracks of
  more than one revolution
  ([emu198x#104](https://github.com/emu198x/emu198x/issues/104)).

### Changed

- `identify_container` names a `UAE--ADF` image as an extended ADF, where it
  used to be reported as an ADF of the wrong size.

## [0.3.14](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.13...format198x-commodore-amiga-adf-v0.3.14) - 2026-12-23

### Added

- Open 82-cylinder double-density images (923,648 bytes), as many magazine disks
  were imaged, with the new `DD_82` geometry
  ([#267](https://github.com/format198x/format198x/issues/267)).
- `Geometry::volume` gives the part of the media AmigaDOS mounts: the first 80
  cylinders. Files are read and written there only, and a change leaves any
  later cylinders as they were.

## [0.3.13](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.12...format198x-commodore-amiga-adf-v0.3.13) - 2026-12-23

### Added

- Names can hold any ISO-8859-1 character, so a file such as `Español.info` can
  be written as well as read
  ([#268](https://github.com/format198x/format198x/issues/268)).

### Changed

- The limit of 30, and the length in `Error::InvalidName`, count characters and
  not bytes.
- `master` and `master_fs` write the program's name into `startup-sequence` as
  ISO-8859-1.

## [0.3.12](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.11...format198x-commodore-amiga-adf-v0.3.12) - 2026-12-23

### Fixed

- Changing a disk made elsewhere no longer damages it. `DiskMut` now finds the
  bitmap where the root block says it is, and clears each block it reuses
  ([#261](https://github.com/format198x/format198x/issues/261),
  [#262](https://github.com/format198x/format198x/issues/262)).
- A change that fails leaves the disk as it was. `write_file` used to lose the
  file it was replacing
  ([#263](https://github.com/format198x/format198x/issues/263)).

### Changed

- `DiskMut::open` refuses a disk whose bitmap is marked invalid, missing or
  damaged, with `Error::Corrupt`.

## [0.3.11](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.10...format198x-commodore-amiga-adf-v0.3.11) - 2026-12-23

### Fixed

- Document what `DiskMut::write_file` loses when it replaces a file: the old
  comment and date, and the protection bits unless you set them with
  `write_file_with_protection`. The behaviour has not changed
  ([#249](https://github.com/format198x/format198x/issues/249)).

## [0.3.10](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.9...format198x-commodore-amiga-adf-v0.3.10) - 2026-12-23

### Fixed

- `Disk::read` no longer reserves memory for whatever size a file's header
  claims. A corrupt header could make it ask for 4 GB; it now reserves no more
  than the file's blocks can hold. It still returns `Error::Corrupt` for such
  a file.

## [0.3.9](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.8...format198x-commodore-amiga-adf-v0.3.9) - 2026-12-22

### Changed

- The code that writes OFS and FFS volumes now lives in
  `format198x-commodore-amiga-dos`, which this crate depends on and shares
  with `format198x-commodore-amiga-hdf`. The images it writes are unchanged.

## [0.3.8](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.7...format198x-commodore-amiga-adf-v0.3.8) - 2026-11-30

### Fixed

- `Disk::check` and `Disk::verify` accept Commodore's own Workbench 1.2 and
  1.3 Extras disks. They reported a broken bootstrap, but those disks were
  formatted and never had `Install` run, so their boot area holds the
  filler Kickstart 1.x `Format` wrote to every sector (each longword `DOS`
  plus a byte). A boot area that is all such filler now counts as
  formatted-but-not-installed, like an all-zero one; one longword of code
  in it is still a broken bootstrap.

All 26 TOSEC Workbench disks, 1.2 to 3.1, pass `check` and `verify` with this
release. That is a local run over private media, recorded in
[#118](https://github.com/format198x/format198x/pull/118); public CI checks
synthetic bytes only.

## [0.3.7](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.6...format198x-commodore-amiga-adf-v0.3.7) - 2026-11-30

### Added

- Read international volumes (`DOS\2` and `DOS\3`), which every Workbench
  3.0 disk is. `Disk::open` used to reject them as corrupt. Names on them
  match regardless of the case of Latin-1 letters as well as ASCII, so
  `CAFÉ` finds `Café`. `Disk::is_international` says which kind a disk
  is, and `DiskMut` keeps an international disk international when it
  edits it. The writer still makes `DOS\0` and `DOS\1`.
- `Error::UnsupportedFilesystem { dos_type }`: `DOS\4` to `DOS\7`
  (directory cache, long names) now fail with this instead of
  `Error::Corrupt`, because the disk is not damaged.

### Fixed

- `Disk::check` and `Disk::verify` accept Commodore's own Workbench 2.04,
  2.05, 3.0 and 3.1 disks, and disks formatted by xdftool. They reported
  "non-existent block 1760 is marked free", but Kickstart 2.04 and later
  mark the free-block map's padding bits free. Those bits are no longer
  checked either way. `Problem::BitmapTailFree` is never reported; it stays
  so code that names it still compiles.
- A bad OFS data block is reported once by `Disk::check`, not twice.
- A hash chain that loops back on itself is reported as a hash-chain loop
  (`Cycle { what: "hash chain" }`, and `"hash chain loop"` from
  `Disk::verify`), not as a directory cycle.

All 26 TOSEC Workbench disks, 1.2 to 3.1, now open, and 23 pass `check`
and `verify`. The other three are 1.x Extras disks whose unused boot block
holds Format's filler (#115).

## [0.3.6](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.5...format198x-commodore-amiga-adf-v0.3.6) - 2026-11-30

### Fixed

- `Disk::read` and `Disk::inspect` now find entries whose names contain
  Latin-1 characters such as `ß`, `é` or `©`. `Disk::list` returned those
  names, but looking them up said "not found". Names are now decoded as
  ISO-8859-1, as AmigaDOS stores them, so a listed name always reads back. Matching still ignores case only for ASCII letters,
  as on the `DOS\0` and `DOS\1` volumes this crate opens.

### Documented

- An HD disk's boot block keeps 880 at offset 8, even though its root block
  is at 1760. Commodore's `Install` writes that value whatever the disk size;
  xdftool writes 1760. A test now pins it.

Creating, writing and deleting still accept ASCII names only, so an entry
with a Latin-1 name can be read but not yet deleted.

## [0.3.5](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.4...format198x-commodore-amiga-adf-v0.3.5) - 2026-11-07

### Added

- `ComponentProvenance::stored_name`: the name as written on the disk for each
  component `Disk::inspect` resolves. AmigaDOS matches names regardless of
  case, so this can differ from the spelling the caller asked for.

## [0.3.4](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.3...format198x-commodore-amiga-adf-v0.3.4) - 2026-10-22

### Fixed

- Accept native AmigaDOS bitmaps that contain data after the allocation map.
  The checker still checks padding in the last word, the checksum of the whole
  block, and which blocks are in use. Writer output stays unchanged (#69).

## [0.3.3](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.2...format198x-commodore-amiga-adf-v0.3.3) - 2026-08-28

### Fixed

- *(adf)* use typed filesystem and case-insensitive paths ([#42](https://github.com/format198x/format198x/pull/42))

## [0.3.2](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.1...format198x-commodore-amiga-adf-v0.3.2) - 2026-08-28

### Added

- *(adf)* expose provenance and verify filesystem semantics

## [0.3.1](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.3.0...format198x-commodore-amiga-adf-v0.3.1) - 2026-08-28

Documentation only. No code changed, and an image built by 0.3.1 is
byte-identical to one built by 0.3.0.

### Fixed

- **A capacity figure in the 0.3.0 notes mixed two kinds of kilobyte**,
  claiming a volume could reach 886 KB on an 880 KB floppy — which cannot be
  true. The disk was named in binary units, as the format always is, and the
  file in decimal, so the smaller number read as the larger. Restated in the
  units the format is described in: a single file reaches about **865K of an
  880K disk**, and **1733K of a 1760K** HD one. The percentages the sentence
  was actually making — 98% against 49% — were right throughout
  ([#28](https://github.com/format198x/format198x/pull/28)).

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.2.3...format198x-commodore-amiga-adf-v0.3.0) - 2026-08-27

The crate gains the layer beneath the filesystem, and high-density support at
both layers. Additive throughout: `Disk`, `Volume`, `master` and `master_fs`
keep their signatures, and every image that built before builds to the same
bytes ([#26](https://github.com/format198x/format198x/pull/26)).

### Added

- **A raw sector layer.** `Image` and `ImageMut` address an ADF's sectors
  directly — by cylinder/head/sector as a drive does, or by logical block as
  AmigaDOS does. `Geometry` describes the media (`DD`, `HD`). Useful for
  bootblock-only disks, copy-protected track data, and emulator floppy
  peripherals, none of which have a filesystem to read. `Image::track` returns
  one contiguous slice, so an MFM encoder can take it without copying.
- **High-density floppies**, at both layers. `Geometry::root_block` derives the
  root's position from Commodore's `rootblock.c` formula instead of the
  hardcoded 880 — 1760 on HD. Verified against images written by amitools'
  `xdftool`, not derived alone. Choose the media with `Volume::set_geometry`.
- **`DiskMut`** — change a disk that already exists. `write_file` (creating or
  replacing in place), `create_dir`, `delete`, `format`, `free_blocks`. Every
  operation maintains the bitmap, splices the directory hash chain, and
  recomputes the checksums it disturbs.
- **`Disk::check`** — an exhaustive verifier reporting every fault rather than
  the first, including whether the bitmap agrees with what is actually
  reachable. Returns a `Report` of `Problem`s; `verify` is unchanged beside it.
- **`identify_container`** is now public: name the container a file is in
  (IPF, DMS, zip, gzip) without opening it.
- `Error::OutOfBounds` and `Error::BadSectorLength` (the enum is
  `#[non_exhaustive]`).

### Fixed

- **`verify` called ordinary data disks corrupt.** It rejected any disk with a
  zero boot-checksum field — which is what AmigaDOS `Format` leaves until
  `Install` writes a bootstrap, and so what most data disks carry. It now
  accepts that state and checks everything else, including looking for the
  bootstrap in sector 0, where the ROM actually executes from.
- **A volume could fill only half its disk.** Blocks were allocated upward from
  the root and never below it, capping an 880K floppy near 432K. Allocation now
  goes through the bitmap, so a single file can reach about 865K of an 880K disk
  and 1733K of a 1760K HD one — 98% of the media rather than 49%.
- Out-of-range sector and block addresses return an error instead of indexing
  out of bounds.

### Changed

- `Volume::build` is expressed over `DiskMut`, so there is one implementation of
  placing a file on an Amiga disk rather than two. Output is byte-identical.
- `Error::DiskFull` and the wrong-size `Error::Corrupt` message no longer name
  double density specifically, now that both geometries are read.

## [0.2.3](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-adf-v0.2.2...format198x-commodore-amiga-adf-v0.2.3) - 2026-08-26

### Fixed

- say which container an ADF image really is, and spec the layers beneath ([#20](https://github.com/format198x/format198x/pull/20))

## [0.2.2](https://github.com/format198x/format198x/compare/format-commodore-amiga-adf-v0.2.1...format-commodore-amiga-adf-v0.2.2) - 2026-08-26

### Other

- stop the ADF manifest describing shipped work as pending ([#9](https://github.com/format198x/format198x/pull/9))

## [0.2.1](https://github.com/format198x/format198x/compare/format-commodore-amiga-adf-v0.2.0...format-commodore-amiga-adf-v0.2.1) - 2026-07-10

### Other

- split the crate into focused modules
