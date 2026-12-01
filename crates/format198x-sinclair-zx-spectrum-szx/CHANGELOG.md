# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-szx-v0.1.0...format198x-sinclair-zx-spectrum-szx-v0.2.0) - 2026-12-01

### Fixed

- *(szx)* [**breaking**] refuse SPCR and AY chunks that are not their fixed sizes
- *(szx)* [**breaking**] refuse a Z80R chunk that is not 37 bytes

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
