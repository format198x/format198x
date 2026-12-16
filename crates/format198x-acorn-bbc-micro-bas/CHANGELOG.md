# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-16

### Added

- `tokenise` turns a numbered BBC BASIC listing into the bytes BASIC II
  stores, including keyword abbreviations, star commands and stored line
  numbers.
- `list`, `list_line` and `listed_form` show a program as the BBC Micro's own
  `LIST` does.
- `lex_line` splits a line into keywords, names, numbers and strings, each
  with its place in the source.

The tests compare 583 lines with what a Model B's BASIC II ROM stored and
listed when they were typed in.
