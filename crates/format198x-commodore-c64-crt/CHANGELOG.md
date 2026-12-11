# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-crt-v0.1.0...format198x-commodore-c64-crt-v0.2.0) - 2026-12-11

### Fixed

- *(commodore-c64-crt)* [**breaking**] refuse a cartridge name that would read back changed
- *(commodore-c64-crt)* end a cartridge name at its first NUL

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-crt` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode C64 CRT images: header, `EXROM`/`GAME` lines, and `CHIP` packets.

Independent versions start at 0.1.0.
