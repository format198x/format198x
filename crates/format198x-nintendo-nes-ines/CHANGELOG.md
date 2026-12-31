# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-nintendo-nes-ines-v0.1.1...format198x-nintendo-nes-ines-v0.1.2) - 2026-12-31

### Added

- *(nintendo-nes-ines)* read every NES 2.0 field

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-nintendo-nes-ines-v0.1.0...format198x-nintendo-nes-ines-v0.1.1) - 2026-12-23

### Fixed

- `mapper_number` is right for old iNES files with text such as `DiskDude!`
  in the header, where it used to be 64 too high. Following the
  [NESdev wiki](https://www.nesdev.org/wiki/INES), byte 7's mapper bits are
  ignored when byte 7 AND `$0C` is `$04`, or when bytes 12 to 15 are not all
  zero. NES 2.0 files are not affected.
- The documentation for `encode` lists the iNES header fields it writes as
  zero, and points to `InesImage::to_bytes` for writing back a parsed file.

## [0.1.0]

### Added

- Dependency-free crate graduated from Emu198x's `format-nintendo-nes-ines`
  at emu198x/emu198x@456ae57b7.
- `InesImage::to_bytes` writes a parsed file back byte for byte. It keeps the
  header bytes the parser does not decode (`header_bytes`) and anything after
  the CHR ROM (`trailing`), and refuses to write a header that no longer
  matches the image's trainer or ROM lengths.
- `encode` writes a new iNES or NES 2.0 file from its parts. NES 2.0 sizes
  use a bank count where one fits and the exponent form otherwise.

Independent versions start at 0.1.0.
