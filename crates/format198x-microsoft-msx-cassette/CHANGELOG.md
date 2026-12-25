# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25

### Added

- `CassetteFile::to_records` writes BASIC programs, text and machine code as the
  MSX ROM records them, and `CassetteFile::read_all` reads every file on a tape.
- `read_cas` and `write_cas` read and write `.cas` images.
- `Speed` and `GAP_MS` give the timing at 1200 and 2400 baud.
