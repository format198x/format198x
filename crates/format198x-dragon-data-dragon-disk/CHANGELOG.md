# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-dragon-data-dragon-disk-v0.1.1...format198x-dragon-data-dragon-disk-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `to_vdk_bytes` returns `Result<Vec<u8>, DragonDiskWriteError>`
  instead of `Vec<u8>`. `DragonDiskWriteError` is new; it and
  `DragonDiskParseError` are `#[non_exhaustive]`.

### Fixed

- `to_vdk_bytes` refuses a disk whose geometry is not 18 sectors of 256 bytes
  (`UnsupportedGeometry`). A VDK header records only tracks and sides, so any
  other geometry read back as a different disk. `from_parts` still accepts
  any geometry.
- `contains_directory_entry` no longer panics on a disk whose sectors are
  empty or shorter than a directory entry.

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-dragon-data-dragon-disk-v0.1.0...format198x-dragon-data-dragon-disk-v0.1.1) - 2026-10-27

### Added

- *(dragon-disk)* rebuild an image from its geometry and sectors

### Added

- Dependency-free crate graduated from Emu198x's `format-dragon-disk` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Named `format198x-dragon-data-dragon-disk`: the manufacturer, Dragon Data,
  then the machine, where Emu198x's name had only the machine.
- Decode and encode VDK images, with sector access and DragonDOS directory lookup.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## Emu198x [format-dragon-disk-v0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-dragon-disk-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Add Dragon runtime snapshots
- Share DragonDOS directory entry lookup
- Add Dragon VDK sidecar export
- Support DragonDOS sector writes
- Add initial DragonDOS VDK disk support
