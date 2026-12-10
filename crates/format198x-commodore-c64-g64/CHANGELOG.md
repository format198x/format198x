# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-g64-v0.1.0...format198x-commodore-c64-g64-v0.2.0) - 2026-12-10

### Fixed

- *(commodore-c64-g64)* [**breaking**] refuse to write G64 images that read back changed or not at all

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-g64` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode G64 images: half-track table, speed zones and raw GCR track data.

Independent versions start at 0.1.0.
