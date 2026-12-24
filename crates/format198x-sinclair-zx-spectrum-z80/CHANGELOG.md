# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.2](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.4.1...format198x-sinclair-zx-spectrum-z80-v0.4.2) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.4.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.4.0...format198x-sinclair-zx-spectrum-z80-v0.4.1) - 2026-12-10

### Fixed

- `encode` refuses a snapshot that stores the same page twice (`DuplicatePage`)
  or a page number above 18 (`UnknownPage`). Both wrote files the reader
  rejects.

## [0.4.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.3.0...format198x-sinclair-zx-spectrum-z80-v0.4.0) - 2026-12-01

### Added

- SLT data, a multi-load game's levels and loading screen stored after the
  memory blocks, is read and written back. 0.3.0 refused any file holding
  it, reading the SLT signature as a broken memory block. `parse` keeps
  each block's type, identifier and data as stored, in table order, in the
  new `Z80Snapshot::slt` field. `SltBlock::expand` decompresses a block;
  `SLT_LEVEL` and `SLT_SCREEN` name the two types libspectrum knows. The
  SLT data must end the file: a table or block cut short is refused with
  `Z80Error::TruncatedSlt`, and `encode` refuses SLT data on a version 1
  snapshot with `Z80Error::SltInVersion1`. All 69 snapshots in TOSEC's
  Spectrum SLT set now read.

### Changed (breaking)

- `Z80Snapshot` has a new public field, `slt`, so a struct literal needs
  `slt: None`.

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.2.0...format198x-sinclair-zx-spectrum-z80-v0.3.0) - 2026-12-01

### Changed (breaking)

- `parse` refuses a damaged snapshot instead of repairing it. It used to
  pad memory the file did not hold with zeros, drop a memory block cut
  off by the end of the file, and read an undefined extension length as
  version 3, then return the snapshot as if it were whole. It now returns
  a new error for each kind of damage:
  - `UnknownExtensionLength`: an extension length other than 23, 54 or 55;
  - `MissingEndMarker`: a compressed version 1 image with no `00 ED ED 00`;
  - `V1Length`: a version 1 image that is not exactly 48K;
  - `TrailingData`: bytes after the version 1 image;
  - `TruncatedBlock`: a memory block cut short;
  - `PageLength`: a block that does not decompress to exactly 16K;
  - `UnknownPage`: a page numbered above 18;
  - `DuplicatePage`: a page stored twice.

  Of the 12,378 snapshots in TOSEC's Spectrum Z80 sets, 13 that used to
  read are now refused; libspectrum refuses 12 of them. Page 0, the 48K ROM, still
  reads, and a byte 12 of `$FF` still reads as 1, as the format says.

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.1.1...format198x-sinclair-zx-spectrum-z80-v0.2.0) - 2026-11-30

### Changed (breaking)

- `machine()` honours bit 7 of byte 37, "modify hardware": a 48K mode
  reads as the new `Machine::Spectrum16K`, a 128K mode as
  `SpectrumPlus2`, and a +3 mode as `SpectrumPlus2A`. These snapshots
  used to be reported as 48K, 128K and +3.
- `Machine` names the computer alone. The new `interface()` returns
  `Interface::Interface1` or `Interface::Mgt` when the hardware mode names
  one, so a 16K or +2 with an interface can be expressed. The variants
  `Spectrum48KInterface1`, `Spectrum48KMgt`, `Spectrum128KInterface1` and
  `Spectrum128KMgt` are removed: test `machine()` and `interface()`
  together instead, for example `Spectrum48K` with
  `Some(Interface::Interface1)`.
- `Machine`, `Interface` and `Z80Error` are `#[non_exhaustive]`, so a
  future machine or error will not be a breaking change. A `match` on any
  of them needs a wildcard arm.

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.1.0...format198x-sinclair-zx-spectrum-z80-v0.1.1) - 2026-11-30

### Fixed

- `machine()` now reads hardware modes 7 and up in a version 2 snapshot as
  the machines they name: +3, Pentagon, Scorpion, Didaktik Kompakt, +2,
  +2A, TC2048, TC2068 and TS2068. It used to report them as unknown. Some
  emulators write these modes into version 2 files, so the format allows
  them in either version, and libspectrum reads them this way.

### Tests

- The version 1 and 2 readers are now checked against libspectrum:
  `snapdump` reads the same files, and the two readers must agree on the
  machine, registers, paging, AY state and memory. A new reference check
  sweeps every hardware mode in version 2 and 3 headers.

## 0.1.0 - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's
  `format-sinclair-zx-spectrum-z80` at emu198x/emu198x@1d70a0a216.
- File-shaped `Z80Snapshot`, `Registers` and `Version` types in place of
  Emu198x's shared machine-state `Snapshot`; the extension bytes are kept
  as stored, with accessors for the paging, AY and `$1FFD` fields.
- Encoding for all three versions, compressed or not, which Emu198x never had.

### Fixed

- The hardware mode now follows the published table for version 3: mode 3
  is a 48K with an M.G.T. interface, 6 a 128K with an M.G.T. interface, and
  7 and 8 a +3. Emu198x read 3 as a 128K, and 6 and 7 as a +2A.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-sinclair-zx-spectrum-z80-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Lock Spectrum SOLID criteria; extract SNA and snapshot crates
- Fix two parse_z80 over-reads (lib.rs:149, lib.rs:163)
- Add format-sinclair-zx-spectrum-z80 (.z80 + .sna snapshots)
