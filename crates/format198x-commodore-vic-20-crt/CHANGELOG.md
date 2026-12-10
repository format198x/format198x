# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-commodore-vic-20-crt-v0.1.0...format198x-commodore-vic-20-crt-v0.1.1) - 2026-12-10

### Fixed

- *(vic-20-crt)* read the name field so parse, encode, parse agrees

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-vic-20-crt` at
  emu198x/emu198x@0169259ca4, with no `serde` or `thiserror`.
- Decode VICE CRT and raw BLK5 VIC-20 cartridge images, and encode generic cartridges as CRT.

Independent versions start at 0.1.0.
