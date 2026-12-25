# The BASIC tokenisers belong in Format198x

**Status:** Active

**Decided:** 2026-09-26

## Decision

The ZX Spectrum and Commodore 64 BASIC tokenisers are published as
`format198x-sinclair-zx-spectrum-bas` and `format198x-commodore-c64-bas`.
Emu198x consumes them but does not own a private copy.

Both crates cover the text-listing boundary: a numbered text listing in, the
bytes the machine stores in program memory out — and, as that work lands,
back out again as the machine's own `LIST` would show it. They are
tokenisers and listers, not a BASIC parser or language toolchain; a
grammar-level parser for the language is a separate, planned project, not
part of Format198x's remit.

Each crate graduated unchanged: same public interface, same tests, same
behaviour, only the crate name and workspace changed.

## BBC BASIC, added 2026-12-16

`format198x-acorn-bbc-micro-bas` covers BBC BASIC II on the same terms. It was
written here, not moved from another project: Build198x needs it to put
Code198x's BBC Micro lessons on tape, and no family project had one. The
tape's blocks went into `format198x-acorn-uef`, whose container they fill.

## Amstrad CPC BASIC, added 2026-12-23

`format198x-amstrad-cpc-bas` covers Locomotive BASIC on the same terms. It too
was written here: Build198x needs it to put CPC BASIC programs on tape.

One crate covers both versions, 1.0 and 1.1, and the caller names the one it
wants. Their stored form is the same, and 1.1 only adds words, so two crates
would share nearly everything. There is no default, because the choice decides
whether `FRAME` is a keyword or a name.

Two checks go beyond the tests in the crate. Random lines, and the BASIC
programs on 1,339 CPC discs from TOSEC, were stored and listed by the crate and
by both ROMs. Every line the ROMs gave an answer for came out the same. The
programs are not ours to include.

## MSX BASIC, added 2026-12-25

`format198x-microsoft-msx-bas` covers MSX BASIC on the same terms, and was also
written here for Build198x's tapes.

There is one version to cover. A Toshiba HX-10, three Sony machines and a
Panasonic one have the same code for storing and listing lines, byte for byte,
and one of the Sony machines is an MSX2.

Characters differ by country. The crate has the set sold in most of Europe,
taken from the pictures in the HX-10's ROM. Others can be added when someone
needs them, without changing what this one does.

Two checks go beyond the tests in the crate. The crate and the HX-10's ROM both
stored and listed 120,000 random lines, and about 135,000 lines from the 651
BASIC programs on 1,700 tapes from a private collection. They differed on four
kinds of line, all on purpose or beyond repair: lines longer than BASIC can read
from the keyboard, lines with no text, code `&HFF`, which has no picture, and
one corrupt line.

## Why now

Build198x needs a `basic` verb — writing runnable BASIC tapes and PRGs from
text listings — making it a consumer that is not the producer. Per
[`../../../decisions/formats-graduate-to-their-own-projects.md`](../../../decisions/formats-graduate-to-their-own-projects.md),
a format crate graduates from the project that first needed it once
something outside that project consumes it; adding a second private copy in
Build198x, or reaching into Emu198x's workspace, would both put a reusable
file-format contract inside one consumer.

Emu198x still carries its own `format-sinclair-zx-spectrum-bas` and
`format-commodore-c64-bas` crates until it switches over to the published
ones and removes the local copies. That switch is tracked by the Emu198x
issue "Use the published format198x BASIC tokenisers", filed in Task 13 of
this plan.

## Evidence

- Both source crates already had no `emu198x`-workspace dependencies and no
  cross-crate `crate::` references outside themselves, so graduating them
  unchanged carries no hidden coupling.
- The carried test suites — 28 Spectrum tests, 10 C64 tests — pass unmodified
  in the new workspace, and `cargo clippy --all-targets -- -D warnings` is
  clean under this workspace's lints.
