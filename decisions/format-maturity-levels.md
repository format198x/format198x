# Every crate carries an evidence level

**Status:** Active

**Decided:** 2026-11-30

## Decision

Format198x grows in two directions at once. Breadth comes from the
graduation rule: a format arrives when a consumer outside its first project
needs it ([`formats-graduate-to-their-own-projects.md`](https://github.com/stevehill1981/198x/blob/main/decisions/formats-graduate-to-their-own-projects.md)).
Depth comes from this record: every crate stands at an evidence level, and
the levels are the same for all of them. A new crate enters at level 0, so
graduating a format gets no harder. A crate rises when it has the evidence
for the next level.

| Level | Name | A crate at this level also has |
|---|---|---|
| 0 | Graduated | No outside dependencies, deterministic output, typed errors instead of panics on hostile input, synthetic tests, and one consumer. Every crate today. |
| 1 | Witnessed | A comparison with an independent implementation that runs and can fail: their encoder into our decoder, and ours into theirs, wherever the format has both. It runs in CI's Reference checks job where the tool can be installed there, or produces a strict local evidence record where it cannot. |
| 2 | Grounded | A named period authority (the software or hardware whose behaviour decides the format, such as Commodore's `Install` or ProTracker's loader), a posted corpus record over real media that sorts every failure by cause, and decision records for each judgement call. |
| 3 | Stable | A stated scope (what it reads, writes and verifies, and what it refuses and why), a settled API, and no known misreading of period media. This is what 1.0 means. |

Levels are cumulative. A crate states its level as a fact about evidence
that exists, never as a target.

Steve accepted this on 2026-11-30, with the four answers under "Settled
questions" below.

## Why

**Today's tests could not see today's bugs.** On 2026-11-30 the ADF crate
passed its CI and agreed with xdftool, yet only 2 of the 20 official
Workbench disks it could open passed its own checker, and it rejected the 6
Workbench 3.0 disks as corrupt (#109, #113, #115). Synthetic tests prove a
crate agrees with itself. A witness proves it agrees with another reading of
the format. Only period media and the period software prove it agrees with
history. Each level adds the check the one below cannot make.

**Modern tools are witnesses, not judges.** On the same day xdftool was wrong
about the HD boot block's root pointer (#82) and right about the bitmap
padding (#109). OpenMPT and xmp loaded a truncated module that ffprobe
refused (#119). Level 1 asks for a witness because independent agreement
catches most mistakes cheaply. Level 2 names the authority, because when the
witnesses disagree, something has to decide.

**One ladder lets breadth and depth coexist.** Holding every new format to
level 2 would stop graduation. Holding none to it would leave 52 crates that
pass their own tests. A shared ladder lets each crate rise when a consumer
depends on it or real media is to hand, without a bespoke standard per crate.

**"Capability, not specifications."** A list of 52 crates is a
specification. A level, and the scope a level-3 crate must state, says what
each crate can actually be trusted to do.

## How a level is recorded

`levels.toml`, at the workspace root, holds one entry per crate:

```toml
[commodore-amiga-ilbm]
level = 1
evidence = ["https://github.com/format198x/format198x/actions/workflows/ci.yml"]
```

`evidence` links what the level rests on: the CI job for a witness, and the
posted corpus record and decision records for level 2. The file sits outside
every crate's package, so recording or changing a level never triggers a
release. Keeping it in each crate's `Cargo.toml` was considered and rejected:
it would have released all 52 crates to add the field, and released a crate
again every time its level changed.

`scripts/levels.py` validates the file and writes `levels.json`, which the
format198x.github.io crate list reads to show each crate's level beside its
version.

## Where every crate stood when this was decided

This is the 2026-11-30 snapshot. `levels.toml` is the live record.

All 52 crates meet level 0. ILBM alone meets level 1. "Next" is the cheapest
evidence that would raise each crate, not a commitment.

| Crate | Level | Evidence today | Next |
|---|---|---|---|
| acorn-adfs | 0 | Corpus test waiting for media | Corpus record |
| acorn-atom-atm | 0 | Synthetic tests | Name a witness |
| acorn-uef | 0 | Chunk handling follows MAME's source (read, not run) | Name a witness |
| amstrad-cpc-dsk | 0 | Decision record | Name a witness |
| apple-ii-woz | 0 | Decision record; external-image test waiting for media | Corpus record |
| atari-8bit-atr | 0 | Corpus test waiting for media | Corpus record |
| atari-8bit-xex | 0 | Synthetic tests | Name a witness |
| atari-st-msa | 0 | Both-directions check against Hatari's `hmsa`, run by hand | Run `hmsa` in Reference checks (Ubuntu packages Hatari) → 1 |
| atari-st-st | 0 | Corpus test waiting for media | Corpus record |
| commodore-amiga-adf | 0 | Period authority named (Commodore's `Install`, `Format` and Workbench disks); 26-disk sweep in #118; Workbench 3.0 corpus record in #57; decision record | Run xdftool in Reference checks → 1, then 2 |
| commodore-amiga-hunk | 0 | Differential test against vasm, run by hand; decision record | Witness record or CI (vasm needs building) → 1 |
| commodore-amiga-ilbm | **1** | Both directions against Netpbm in Reference checks (#99) | Period authority and corpus → 2 |
| commodore-amiga-mod | 0 | Corpus record: 14 of 15 real modules round-trip; one truncated (#119) | Settle #119; witness (OpenMPT or xmp) → 1 |
| commodore-amiga-powerpacker | 0 | Corpus record on the Gathering '92 disk (#57) | Name a witness |
| commodore-c128-d71 | 0 | Both directions against VICE 3.10 `c1541`, run by hand | Run `c1541` in Reference checks → 1 |
| commodore-c64-art-studio | 0 | Synthetic tests | Name a witness |
| commodore-c64-bas | 0 | Expected bytes frozen from petcat 3 | Run petcat in Reference checks → 1 |
| commodore-c64-crt | 0 | Synthetic tests | Name a witness |
| commodore-c64-d64 | 0 | Synthetic tests | `c1541`, as D71/D81 → 1 |
| commodore-c64-d81 | 0 | Both directions against VICE 3.10 `c1541`, run by hand | Run `c1541` in Reference checks → 1 |
| commodore-c64-g64 | 0 | Synthetic tests | Name a witness |
| commodore-c64-koala | 0 | Synthetic tests | Name a witness |
| commodore-c64-p00 | 0 | Synthetic tests | Name a witness |
| commodore-c64-prg | 0 | Synthetic tests | Name a witness |
| commodore-c64-t64 | 0 | Synthetic tests | Name a witness |
| commodore-c64-tap | 0 | Synthetic tests | Name a witness |
| commodore-vic-20-crt | 0 | Synthetic tests | Name a witness |
| deflate | 0 | Both directions against CPython's zlib and gzip, run by hand | Run it in Reference checks (Python is already there) → 1 |
| dragon-data-dragon-bin | 0 | Synthetic tests | Name a witness |
| dragon-data-dragon-cas | 0 | Synthetic tests | Name a witness |
| dragon-data-dragon-disk | 0 | Synthetic tests | Name a witness |
| dragon-data-dragon-pak | 0 | Synthetic tests | Name a witness |
| jupiter-ace-ace | 0 | Synthetic tests | Name a witness |
| memotech-mtx-mtx | 0 | Corpus test waiting for media | Corpus record |
| nintendo-famicom-fds | 0 | Corpus test waiting for media | Corpus record |
| nintendo-game-boy-cartridge | 0 | Corpus test waiting for media | Corpus record |
| nintendo-nes-ines | 0 | Corpus test waiting for media | Corpus record |
| nintendo-snes-sfc | 0 | Corpus test waiting for media | Corpus record |
| sinclair-zx-spectrum-bas | 0 | Synthetic tests | Name a witness |
| sinclair-zx-spectrum-mdr | 0 | Corpus test waiting for media | Corpus record |
| sinclair-zx-spectrum-rzx | 0 | Synthetic tests | Name a witness |
| sinclair-zx-spectrum-scr | 0 | Synthetic tests | Name a witness |
| sinclair-zx-spectrum-sna | 0 | Synthetic tests | Name a witness |
| sinclair-zx-spectrum-szx | 0 | Test waiting for Emu198x's Spectrum test files | Corpus record |
| sinclair-zx-spectrum-tap | 0 | A real tape frozen from SjASMPlus 1.21.0 | Name a running witness |
| sinclair-zx-spectrum-z80 | 0 | Synthetic tests | Name a witness |
| sinclair-zx80-o | 0 | Synthetic tests | Name a witness |
| sinclair-zx81-p | 0 | Corpus test waiting for media | Corpus record |
| snk-neo-geo-romset | 0 | MAME's file naming; corpus test waiting for media | Corpus record |
| spectravideo-svi-cas | 0 | Layout follows MAME's `svi_cas.cpp` (read, not run) | Name a witness |
| tangerine-oric-tap | 0 | Decision record | Name a witness |
| tzx | 0 | Decision record | Name a witness |

Frozen output from another tool (C64 BAS, Spectrum TAP) is evidence, but not
a witness at level 1: the tool no longer runs, so it cannot disagree with a
change. A corpus record alone does not skip level 1; PP20 and MOD hold one
and still stand at 0.

The quickest gains are D71, D81, MSA and DEFLATE, whose witnesses already
exist and only need to run in CI, and ADF, which needs only an xdftool check
to stand at level 2.

## Settled questions

1. **One cumulative level, not separate marks.** It is the simplest to read
   and to state. ADF stands at 0 until its witness runs, which is cheap to
   fix, and the rule stays the same for every crate.
2. **The site reads a generated `levels.json`.** crates.io's API does not
   return package metadata. CI checks that the committed `levels.json`
   matches `levels.toml`.
3. **CI enforces the evidence.** `levels.py --check` fails for a crate
   missing from `levels.toml` or unknown to the workspace, for a level above
   0 without an `evidence` link or a Reference check that exercises it, and
   for a level above 1 without a decision record naming its period
   authority.
4. **A format with no runnable independent implementation** may stand at
   level 1 by an explicit exemption in its decision record, which names why
   no witness can run. It is never capped at 0 for want of one.

## Drift triggers

- **"Bump it to level 2, the tests are thorough"** — a level records evidence
  that exists outside the crate's own tests, not how thorough they are.
- **"xdftool agrees, so it's right"** — a witness is level 1. When witnesses
  disagree, the period authority decides.
- **"Hold this new format until it's grounded"** — graduation stays at level
  0. Depth is never a gate on breadth.
