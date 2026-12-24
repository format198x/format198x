# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-mdr-v0.1.2...format198x-sinclair-zx-spectrum-mdr-v0.1.3) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-mdr-v0.1.1...format198x-sinclair-zx-spectrum-mdr-v0.1.2) - 2026-12-24

### Fixed

- *(mdr)* compute the checksum from the Interface 1 ROM's own rule

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-mdr-v0.1.0...format198x-sinclair-zx-spectrum-mdr-v0.1.1) - 2026-12-10

### Fixed

- `MdrImage::sector` and `MdrImage::sector_header` return `None` for an index
  so large that its byte offset overflows. They panicked.

## [0.1.0] - 2026-11-07

### Added

- Dependency-free crate graduated from Emu198x's
  `format-sinclair-zx-spectrum-mdr` at emu198x/emu198x@663fbacd5.
- Read and write `.mdr` cartridges, decode sector headers and compute the
  Interface 1 checksum.

Independent versions start at 0.1.0.
