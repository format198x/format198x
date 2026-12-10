# Format198x

> Read [`PRINCIPLES.md`](PRINCIPLES.md) first. [`MANIFESTO.md`](MANIFESTO.md) is why the project exists.

The 198x family's standalone retro disk- and media-**format** crates: small
Rust libraries, free of outside dependencies, that read and write the on-disk
formats of 1970s–1990s computers. See the umbrella's project context (private; not part of this repository) for umbrella
context and cross-project rules.

## What this is

A workspace of independent crates, each with its own version and its own
crates.io release — no shared lockstep. They exist in their own right: any Rust
tool or emulator can depend on one without taking on the rest of the family.

User-facing overview is in [`README.md`](README.md).

## Where a format comes from

A format crate is not started here. It graduates here from the project that
first needed it, once it has a standalone consumer — see
the umbrella's decision *A format graduates out of the project that first needed it* (private; not part of this repository).
Before adding a crate, check that the format has left its originating project
for a reason that decision recognises. Emu198x's `format-*` layouts are the
exception: since 2026-10-25 they all move here, second reader or not
([`decisions/emu198x-layouts-graduate-together.md`](decisions/emu198x-layouts-graduate-together.md)).

## Naming

`format198x-{manufacturer}-{system}-{format}`. The org prefix is mandatory: a
registry entry has no folder to sit in, so the name is the only place its
provenance can live. See
the umbrella's decision *Published crates carry their org as a prefix* (private; not part of this repository).

## Evidence

A format crate encodes a claim about how bytes are laid out on real media. That
claim is answerable to the prose layers — the project's private reference library, which is never cited by path; cite the published source by name (title, publisher or author, year, page or section), and the umbrella's syntheses (private; not part of this repository) — and to the artefacts themselves.
Cite upward when the layout is not obvious, and prefer a round-trip test against
a real image over a restatement of a secondary source.

## Decisions

Per-crate design rationale lives in [`decisions/`](decisions/) — why a crate is
written the way it is, and the constraints a change must not break. A crate that
graduates here brings its design record with it; the originating project keeps
only the decision that made the format *its* concern in the first place.

Cross-project rules stay at the umbrella. Graduation, naming and releasing are
linked above, not restated here.

## Releasing

Published crates follow
the umbrella's decision *how a published crate lands work and describes a release* (private; not part of this repository).
