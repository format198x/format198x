# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-23

### Added

- `tokenise` turns a numbered Amstrad CPC listing into the bytes Locomotive
  BASIC 1.0 or 1.1 stores.
- `list`, `list_line` and `listed_form` show a program as the CPC's own `LIST`
  does.
- `lex_line` splits a line into keywords, names, numbers and strings, each
  with its place in the source.

The tests compare 450 lines with what the ROMs of a CPC 464 and a CPC 6128
stored and listed.
