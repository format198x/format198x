# Spectrum corpus: TAP, TZX, Z80, SNA and SZX to level 2

Level 1 shows these crates agree with libspectrum on files we built.
Level 2 asks whether they read real files the way the period software
does. This plan runs each crate over the TOSEC ZX Spectrum set, holds every
file to libspectrum, sorts every disagreement by cause, and names the
authority that settles each one. One crate at a time, one PR each.

## Ground rules

- **The media never leaves this Mac.** It is copyrighted. Runs read a local
  copy unpacked into the session scratchpad and delete it afterwards. The
  posted record names the TOSEC set and its DAT date, counts, and a
  manifest hash, never a file. A file is named only where its name is
  needed to explain a disagreement, and then by its TOSEC title alone.
- **One Time Capsule enumeration at a time.** Copy each format folder once,
  then work from the local copy.
- **libspectrum is a witness, not the judge.** Where it and this crate
  disagree, the authority decides. An accepted difference is described by
  its mechanism (for example "libspectrum ignores the byte 12 = `$FF`
  rule"), never by a list of files.
- **A corpus check must be able to fail.** Each check is shown failing
  against a mutated crate, and twice in a row it gives the same record.

## The harness (step 0)

1. **Corpus copy.** For each format, copy the `[FMT]` folders from every
   TOSEC Spectrum category (Games, Applications, Demos, Educational,
   Covertapes, Compilations and the rest) and unzip each archive into
   `scratchpad/spectrum-corpus/<fmt>/`. Record the TOSEC DAT date, the
   archive count and a manifest hash. The TAP folder alone holds 20,495
   game archives (455 MB zipped).
2. **One Linux container.** A Rust image with `fuse-emulator-utils` 1.4.3
   (libspectrum 1.5.0), built from a Dockerfile in the scratchpad. The
   corpus copy and the worktree are mounted, and the whole sweep runs
   inside, so each file costs a process spawn rather than a container
   start.
3. **Corpus tests.** Each crate gets an ignored test in `tests/corpus.rs`,
   pointed at a directory by an environment variable. For every file it
   reads the file with this crate and with the libspectrum tool, then
   records one outcome:
   - both read, and every compared field agrees;
   - both read and disagree on a named field;
   - only this crate reads it, or only libspectrum does;
   - both refuse it.
   The test prints the counts and each unexplained file's content hash, and
   fails when any disagreement is not explained by a stated mechanism.
4. **Evidence record.** `scripts/check-corpus.py` gains the five checks,
   with the tool variables passed through, so each run prints the
   existing JSON record: revision, tool versions, manifest hash and
   outcome counts.

## The crates

Each step: write the corpus test; run it; investigate every disagreement;
fix this crate's bugs in their own commits (with releases, as usual);
write the decision record naming the authority and each judgement call;
post the corpus record on a tracking issue; raise `levels.toml` to 2.

1. **TAP.** Authority: the 48K ROM's `LD-BYTES` (Ian Logan and Frank
   O'Hara's disassembly, in `reference/`), which decides what a block's
   flag, length and parity mean. Compared with `tzxlist`: block count,
   each block's length and flag, and for headers the type, name and
   lengths. This crate's parity check must agree with the ROM's rule on
   every block.

   *Done 2026-12-01.* Over 31,064 distinct tapes, the sweep found one bug.
   A flag-only block gained a parity byte on write-back; that was fixed in
   0.3.0 (#147). `tzxlist` prints no flag for a data block, so the check
   compares each block's length, its parity verdict and all 17 header
   bytes, and requires a byte-for-byte write-back. The judgement calls are
   in `decisions/sinclair-zx-spectrum-tap.md`.
2. **TZX.** Authority: the TZX specification (1.13 in `reference/`, 1.20
   current) for the container, and the ROM for standard-speed data.
   Compared with `tzxlist`: block IDs in order, data lengths and pause
   lengths. TZX holds the most odd blocks (custom loaders, archive info,
   glue), so expect the most decisions here.

   *Done 2026-12-01.* Over 29,533 distinct tapes, the sweep found the
   crate refusing every block ID it did not list, reading `$2A` by its
   length field, and refusing 11 tapes for their version. 0.2.0 frames
   every TZX 1.20 block by its own length and anything newer by the
   extension rule (#153), and reads a tape whatever version it declares
   (#156). TZX 1.20 is now in `reference/`. The check grew from lengths
   and pauses to everything `tzxlist` prints for a block, byte for byte.
   The crate does not interpret standard-speed data, so the ROM had
   nothing to decide. The judgement calls are in `decisions/tzx.md`.
3. **Z80.** Authority: Gerton Lunter's Z80 emulator and its format
   description, which defined the format, with the extensions later
   emulators added. Compared with `snapdump`, field by field, as the
   level-1 check already does.

   *Done 2026-12-01.* Over 12,378 distinct snapshots, every one this
   crate reads lists in `snapdump` exactly as the crate decoded it. The
   check covers the whole listing, not a chosen few fields. The sweep
   found the crate repairing damaged files without a word: padding
   short memory with zeros, dropping cut-off blocks, and reading an
   undefined extension length as version 3. 0.3.0 refuses them (#157).
   The World of Spectrum format description is now in `reference/`.
   1,352 Games archives could not be read from the disk they are stored
   on. The judgement calls are in
   `decisions/sinclair-zx-spectrum-z80.md`.
4. **SNA.** Authority: the format's documented layout as Mirage's
   Microdriver wrote it, with the 128K extension. Compared with
   `snapdump`.

   *Done 2026-12-01.* Of 296 distinct snapshots, 293 list in `snapdump`
   exactly as the crate decoded them, and 3 too-short files are refused
   by both readers. The sweep found no bug, but the crate ignored bytes
   after a snapshot and never checked a duplicated bank. 0.2.0 refuses
   both, as Z80 does (#160). The emulator file formats page is now in
   `reference/`. The judgement calls are in
   `decisions/sinclair-zx-spectrum-sna.md`.
5. **SZX.** Authority: Spectaculator's ZX-State specification. Compared
   with `snapdump`. The set is small, so this step is short.

   *Done 2026-12-01.* Of 61 distinct snapshots, 59 list in `snapdump`
   as the crate decoded them, and 2 written by libspectrum 0.5.0.1 agree
   once A and F are swapped, a bug in that writer which libspectrum
   corrects for. Every file writes back byte for byte. The sweep found no
   bug. The zx-state 1.5 specification is now in `reference/`. The
   judgement calls, and one open question about short `Z80R` blocks, are
   in `decisions/sinclair-zx-spectrum-szx.md`.

RZX and Spectrum BASIC are out of scope here. TOSEC holds few RZX files.
BASIC could later reuse the TAP corpus's program blocks against
`listbasic`.

## Verification

For each crate:

- The corpus test passes, and a second run gives the same record.
- A mutation of the crate (one per field it compares) makes it fail.
- `scripts/check-corpus.py --strict` prints the record, with no local paths
  in it.
- The record is posted on the tracking issue and linked from `levels.toml`,
  and `scripts/levels.py --check` passes.
- The unpacked corpus and the container image are deleted.
