# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-sna-v0.2.0...format198x-sinclair-zx-spectrum-sna-v0.2.1) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-sna-v0.1.0...format198x-sinclair-zx-spectrum-sna-v0.2.0) - 2026-12-01

### Changed (breaking)

- `parse` refuses a damaged snapshot instead of ignoring the damage. The
  format fixes a snapshot's length (49,179 bytes for 48K; 131,103 or
  147,487 for 128K, as the paged bank decides) and stores a paged bank 2
  or 5 twice. `parse` used to read a longer file and drop the extra bytes,
  and never compared the two copies. It now returns
  `SnaError::TrailingData` for bytes after the snapshot and
  `SnaError::DuplicateBankDiffers` for two different copies. `encode`
  refuses the latter too. None of the 296 snapshots in TOSEC's Spectrum
  SNA sets is affected.
- `SnaError` is `#[non_exhaustive]`, so a future error will not be a
  breaking change. A `match` on it needs a wildcard arm.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's
  `format-sinclair-zx-spectrum-sna` at emu198x/emu198x@1d70a0a216.
- File-shaped `Sna`, `Registers` and `Extension128` types in place of
  Emu198x's shared machine-state `Snapshot`, so 48K and 128K snapshots
  (five or six trailing banks) write back byte for byte.
- `Sna::new_48k` pushes the PC as `.sna` writers do; `Sna::pc` and
  `Sna::bank` read the PC and banks back.
- Encoding, which Emu198x never had.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-sinclair-zx-spectrum-sna-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Lock Spectrum SOLID criteria; extract SNA and snapshot crates
