# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-szx-v0.2.0...format198x-sinclair-zx-spectrum-szx-v0.2.1) - 2026-12-24

### Dependencies

- updated the following local packages: format198x-deflate

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-szx-v0.1.0...format198x-sinclair-zx-spectrum-szx-v0.2.0) - 2026-12-01

### Changed (breaking)

- The `Z80R`, `SPCR` and `AY\0\0` views refuse a chunk that is not its
  fixed size (37, 8 and 18 bytes) with the new `SzxError::ChunkLength`.
  The zx-state specification gives each block the same size in every
  version, and libspectrum refuses any other size. 0.1.0 read a `Z80R` of
  29 to 36 bytes with no timing, and ignored extra bytes in `SPCR` and
  `AY`. None of the 61 snapshots in TOSEC's Spectrum SZX sets is affected.
- `Z80Registers::timing` is a `Z80Timing`, not an `Option`, because every
  valid `Z80R` has it. Code that reads it drops its `Some`/`unwrap`.
- `SzxError` is `#[non_exhaustive]`, so a future error will not be a
  breaking change. A `match` on it needs a wildcard arm.

## [0.1.0] - 2026-10-27

### Added

- SZX container graduated from Emu198x's
  `format-sinclair-zx-spectrum-szx` at emu198x/emu198x@1d70a0a216: lossless
  chunk reading and writing, with views and constructors for `Z80R`
  (including its T-state tail), `SPCR`, `RAMP` and `AY`.
- Encoding, which Emu198x never had.
- Compressed `RAMP` pages: `RamPage::page` inflates with
  `format198x-deflate`, the crate's one dependency, and checks the page is
  16K; `Chunk::compressed_ram_page` writes one.

### Changed

- `RAMP` pages are kept as stored, so files write back byte for byte, and
  inflated on request. Machine ids and bank numbers are reported raw;
  mapping them to a machine stays in Emu198x.

Independent versions start at 0.1.0. Emu198x's crate never kept a changelog.
