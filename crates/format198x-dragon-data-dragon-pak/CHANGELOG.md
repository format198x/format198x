# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-dragon-data-dragon-pak-v0.1.0...format198x-dragon-data-dragon-pak-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `DragonPakEncodeError` has a new variant,
  `CompressionMarkerAddress`. It and `DragonPakParseError` are now
  `#[non_exhaustive]`, so a `match` on either needs a wildcard arm.

### Fixed

- `encode_pcdragon_snapshot` refuses a load address of `$FFF5`. The reader
  takes that address as the compression marker, and this encoder never
  compresses, so the file read back as a different snapshot or not at all.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-dragon-pak` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Named `format198x-dragon-data-dragon-pak`: the manufacturer, Dragon Data,
  then the machine, where Emu198x's name had only the machine.
- Decode Dragon cartridge images and PC-Dragon PAK snapshots.
- Encode cartridge ROMs and uncompressed PC-Dragon snapshots.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## Emu198x [format-dragon-pak-v0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-dragon-pak-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Add Dragon runtime snapshots
- Fix PC-Dragon PAK display state decode
- Add Dragon cartridge and PAK snapshot media
