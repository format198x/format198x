# Decision: the Amiga MOD crate's authority, witnesses and exemption

**Status:** Active, binding for `format198x-commodore-amiga-mod`.

**Decided:** 2026-11-30, under
[`format-maturity-levels.md`](format-maturity-levels.md).

## Period authority

ProTracker decides what a MOD file means: its replay routine and loader,
in the 2.3 sources: Olav Sørensen's *ProTracker V2.3F Replay Routine (CIA)*
(`protracker-23f-replay-cia.s`, 8bitbubsy/pt23f on GitHub, 2025) and Frank
Wille's *Protracker V2.3B Playroutine* version 6.3 (`protracker-23b-playroutine.asm`, 2023). Modern
players are witnesses. Where this crate departs from ProTracker, it says
why:

- **Pattern count.** ProTracker 2.3F's `mt_init` takes the highest pattern
  number in all 128 order entries, plus one (`protracker-23f-replay-cia.s`,
  lines 255–265). Real files leave junk in the entries the song never plays,
  so `decode` measures the pattern region from the file's own size instead,
  and settles a disputed final block by whether it reads as pattern data.
  The reasoning is in `src/parse.rs`.
- **Truncated modules (#119).** A file cut short of its sample data cannot be
  measured by its size. `decode_truncated` lets the played entries set the
  minimum and treats ProTracker's count as an upper limit, reached only while
  each further block reads as pattern data. The reasoning is in
  `src/truncated.rs`.

## Witnesses

OpenMPT (`openmpt123`) and xmp are independent MOD readers. CI's reference
check `mod-encode` builds modules with this crate and holds both players to
the title, channel, order and pattern counts it wrote, and xmp to each
sample's name, volume and presence of data.

## Level-1 exemption: no independent writer

Level 1 asks for a witness in both directions where the format has two. MOD
has two, but no independent MOD writer runs in CI. OpenMPT's tracker and
MilkyTracker are interactive applications, libopenmpt and xmp only read, and
ProTracker itself runs only on an Amiga. So the other direction, files
written by period software read here, rests on real modules: the Gathering
'95 corpus record on #57 and the 15 modules in #130, all decoding and
round-tripping byte for byte. This exemption lapses when a scriptable
independent writer can run in CI.

## Drift triggers

- **"Count patterns the way ProTracker does"** — ProTracker trusts junk in
  unplayed order entries. Follow it only where the file gives nothing better.
- **"The players load it, so it's right"** — a witness catches mistakes. It
  does not decide the format; ProTracker does.
