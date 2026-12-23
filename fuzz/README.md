# Fuzzing

Every format crate's readers run under [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz), looking for panics, hangs and runaway allocation on hostile input. A crash is a bug in the reader: it should return a typed error instead. The family-wide rule is the umbrella's `decisions/fuzz-untrusted-input.md`.

There is one target per crate, named after the crate without its `format198x-` prefix, plus `deflate-roundtrip`, which checks that DEFLATE, zlib and gzip read back what they write. Each target also formats every result and error, so a panic in a `Display` or `Debug` impl counts too.

Writers are fuzzed too, because tools master user-supplied files, names and addresses onto images, so their arguments are untrusted. Each `<crate>-write` target builds the arguments of a crate's writers, encoders and mutators from the input, and checks three things: nothing panics, whatever the writer accepts the crate's own reader also accepts, and what was written reads back. Where a format promises a transformation (padding, name case, a truncated name), the target asserts that and cites the doc line. Most also have a reparse mode, chosen when the first byte's low three bits are zero: the rest of the input is parsed, written back and parsed again, and the two parses must agree. The `seedgen` step copies the reader seeds into each such target with a leading zero byte. `args.rs` holds the helpers that turn input bytes into sizes, names and payloads.

A `Finding:` comment in a writer target marks input the crate's writer accepts but its reader rejects or reads back differently. The target steps round that input, so the run can go on, and checks only that nothing panics. Remove the guard when the crate rejects the input: a `Finding (#N):` guard must be removed in the PR that fixes issue #N.

## Running a target

Use the pinned stable toolchain with no sanitizer. The crates forbid `unsafe`, so a sanitizer would add nothing.

```sh
cargo install cargo-fuzz
(cd fuzz && cargo run --locked -p format198x-seedgen)   # writes fuzz/seeds/
cargo fuzz run --sanitizer none commodore-c64-d64 fuzz/corpus/commodore-c64-d64 fuzz/seeds/commodore-c64-d64 -- -max_len=2097152
```

`-max_len` matters: without it libFuzzer stays near 4 KB, and most disk images are larger.

## Inputs

- `seeds/<target>/` is generated, not committed: `seedgen` builds synthetic files, including one at every size each format accepts, with the crates' own writers or minimal hand-built headers. It checks that each target's reader accepts every seed. `seedgen/src/faults.rs` adds ADF, D64, D71 and D81 images with one deliberate fault each, and checks that the reader reports that fault. All the seeds come to about 115 MB, which is why CI generates them on each run.
- `regressions/<target>/` holds minimised inputs that once crashed. Add the input with the fix, so CI replays it on every pull request.

Never use real disk images, tapes or ROMs as seeds or regressions: they are usually copyrighted.

## CI

`.github/workflows/fuzz.yml` calls the family's shared `rust-fuzz.yml`. On a pull request it builds every target and replays the seeds and regressions once. A daily run fuzzes each target for a minute and opens an issue if anything crashes.

To see what a target reaches, `cargo fuzz coverage --sanitizer none <target> <corpus dirs>` writes coverage data that `llvm-cov` from the `llvm-tools-preview` component can report on.
