# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.5](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-trd-v0.1.4...format198x-sinclair-zx-spectrum-trd-v0.1.5) - 2026-12-30

### Added

- Open an image whose unused end was left out, using `Disk::from_bytes`. The
  missing sectors are read as zeros. `decode` still rejects such an image.
- `Error::MissingFileData`, for a short image that lacks data of a file in its
  catalogue. It names the file.

## [0.1.4](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-trd-v0.1.3...format198x-sinclair-zx-spectrum-trd-v0.1.4) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.1.3](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-trd-v0.1.2...format198x-sinclair-zx-spectrum-trd-v0.1.3) - 2026-12-24

### Added

- Make the header of a Hobeta file, which keeps one TR-DOS file outside a disk
  image, using `hobeta_header`.
- Read the files of an image whose unused end was left out, using `directory`.
  `decode` still rejects such an image. `Entry::offset` and `Entry::length` say
  where a file is.

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-trd-v0.1.1...format198x-sinclair-zx-spectrum-trd-v0.1.2) - 2026-12-24

### Added

- Change the files on a TR-DOS disk one at a time, using `Disk`: add one,
  delete one, or add data to the end of one. The catalogue and the disk
  information stay in step, and a change that fails leaves the disk as it was.
  `pack_files` builds the same disks as before.

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-trd-v0.1.0...format198x-sinclair-zx-spectrum-trd-v0.1.1) - 2026-12-01

### Added

- *(trd)* build disk images from a catalogue and sectors
