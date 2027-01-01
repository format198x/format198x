# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-crt-v0.2.0...format198x-commodore-c64-crt-v0.2.1) - 2027-01-01

### Added

- *(commodore-c64-crt)* read and write C128 cartridges

### Added

- Read and write C128 cartridges, which use the same file with the signature
  `C128 CARTRIDGE`: `parse_as` and `encode_as` take a `CrtSystem`, and `system`
  says which one an image is for. `parse` and `encode` are still the C64's.

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-crt-v0.1.0...format198x-commodore-c64-crt-v0.2.0) - 2026-12-11

### Changed

- **Breaking:** `CrtEncodeError` has a new variant, `NameChangesOnRead`, and
  it and `CrtParseError` are now `#[non_exhaustive]`, so a `match` on either
  needs a wildcard arm.

### Fixed

- `parse` ends a cartridge name at its first NUL, as VICE does; the rest of
  the 32-byte field is padding. A name field holding a NUL and then other
  bytes, such as a carriage return, kept the NUL in the name, so the
  cartridge re-encoded as a different one.
- `encode` refuses a name that holds a NUL or ends in whitespace
  (`NameChangesOnRead`). The reader stops at the NUL and trims the
  whitespace, so the name read back changed.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-crt` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode C64 CRT images: header, `EXROM`/`GAME` lines, and `CHIP` packets.

Independent versions start at 0.1.0.
