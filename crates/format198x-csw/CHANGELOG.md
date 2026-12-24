# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-csw-v0.2.0...format198x-csw-v0.2.1) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.2.0](https://github.com/format198x/format198x/releases/tag/format198x-csw-v0.2.0) - 2026-12-02

### Added

- Read standalone CSW 2.00 cassette recordings with either RLE or zlib-compressed
  RLE. The decoder checks the declared pulse count and bounds decompression.

### Changed

- `Recording` now implements `Clone` but no longer implements `Copy`. Pulse
  iterators borrow the recording, which can own decompressed pulse data.
  Existing calls to `decode` keep the same signature.
