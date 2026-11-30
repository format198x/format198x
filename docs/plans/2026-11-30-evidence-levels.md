# Evidence levels: first steps

Approved scope: `decisions/format-maturity-levels.md`, accepted 2026-11-30 with
the recommended answer to each open question. Levels live in one workspace
file, not in each crate's `Cargo.toml`, so recording or changing a level never
triggers a release. One PR per step; each is verified before the next.

Steps 2 and 3 run in the other order: `levels.py` checks each level-1 crate
against the reference runner's table, so the runner comes first.

1. **Accept the decision.** Mark it Active, settle the four open questions as
   recommended, and describe `levels.toml` as the record. *Verify:* the record
   reads as binding and names every mechanism the later steps build.
2. **Record today's levels.** Add `levels.toml` (all 52 crates: ILBM at 1, the
   rest at 0) and `scripts/levels.py`. The script fails if a workspace crate is
   missing or unknown, if a level is outside 0–3, if a level above 0 lacks
   evidence or a Reference check, or if a level above 1 lacks a decision
   record. It writes `levels.json` for the site, and `--check` fails when the
   committed file is stale. CI runs `--check`. *Verify:* the check passes, then
   fails on each broken input (missing crate, level 1 without evidence, stale
   JSON), and the CI step fails when the script crashes.
3. **One reference runner.** Generalise `scripts/check-ilbm-reference.py` into
   `scripts/check-reference.py`: one table of checks, each naming its crate,
   tool, version command and test, with the same JSON record. Add checks for
   D71 and D81 (VICE `c1541`), MSA (Hatari `hmsa`, over synthetic `.st` images
   the runner generates), and DEFLATE (CPython). The Reference checks job
   installs each tool and runs `--strict`. *Verify:* every check passes in CI
   with its tool's version recorded; each fails, locally, with its tool hidden.
4. **An xdftool witness for ADF.** Add an ignored test in both directions:
   xdftool-made OFS/FFS, DD/HD disks read back through `Disk` with `check`
   sound, and `Volume`-made disks listed and read back by xdftool. Add it to
   the runner, with amitools installed in CI. *Verify:* it passes in CI, and
   fails against a deliberately wrong reader.
5. **Raise the levels the evidence now supports.** D71, D81, MSA and DEFLATE to
   1, and ADF to 2, each with its evidence links. *Verify:* `levels.py --check`
   passes, and refuses each raise with its evidence removed.
6. **Show levels on the site.** The format198x.github.io build reads
   `levels.json` from `main` and shows each crate's level. A missing or
   malformed file fails the build, as crates.io does. *Verify:* tests, build,
   and a screenshot at 1280px and 375px.

Out of scope here: raising any other crate, MOD's #119, and level-3 criteria
beyond what the record states.

## Verification

All six steps landed on 2026-11-30: #122 (decision), #123 (runner), #124
(levels), #125 (ADF witness and level 2), format198x.github.io#7 (site),
plus #126, apt retries after a mirror outage failed the newly required check.

- The runner passed every check locally (VICE 3.10, Netpbm 10.86, CPython
  3.15 with zlib 1.2.12, amitools 0.10.0) and in CI (VICE 3.9, Netpbm
  11.10.2, CPython 3.14 with zlib 1.3.1). `hmsa` compared all three synthetic
  images. Do-nothing `c1541` and `hmsa` fail `d71`, `d81` and `msa`.
- The xdftool witness fails on a reader that reads a file one byte short
  and, separately, on a writer that records it one byte long.
- `levels.py --check` fails, with its own message, on each of: a missing
  crate, an unknown crate, a level outside 0–3, level 1 without evidence or
  a reference check, an evidence path that does not exist, level 2 without
  a decision record, and a stale `levels.json`.
- Reference checks and Evidence levels are required on `main`. The live site
  shows 46 crates at level 0, 5 at level 1 and ADF at level 2.
