# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-z80-v0.1.1...format198x-sinclair-zx-spectrum-z80-v0.2.0) - 2026-11-30

### Added

- *(z80)* [**breaking**] report 16K, +2 and +2A snapshots, with interfaces apart from the machine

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
