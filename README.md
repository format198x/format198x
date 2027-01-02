# format198x

Retro disk- and media-**format** libraries for the [198x] family — a workspace
of small Rust crates, free of outside dependencies, that read and write the
on-disk formats of 1970s–1990s computers.

Each crate is independent: its own version, its own crates.io release, no shared
lockstep. They exist in their own right — usable by any Rust tool or emulator,
not just the 198x projects.

## Crates

| Crate | Format | crates.io |
|-------|--------|-----------|
| [`format198x-acorn-adfs`](crates/format198x-acorn-adfs) | Acorn ADFS old-map floppy images — format, map, blank discs, root directory | Initial release |
| [`format198x-acorn-atom-atm`](crates/format198x-acorn-atom-atm) | Acorn Atom `.atm` program images — read, write | Initial release |
| [`format198x-acorn-bbc-micro-bas`](crates/format198x-acorn-bbc-micro-bas) | BBC BASIC II listings — tokenise to stored bytes, list as the BBC Micro does | Initial release |
| [`format198x-acorn-dfs`](crates/format198x-acorn-dfs) | Acorn DFS discs for the BBC Micro, `.ssd` and `.dsd` — catalogue and files, read, write | Initial release |
| [`format198x-acorn-uef`](crates/format198x-acorn-uef) | Acorn UEF tape images — lossless chunk container, tape chunks, BBC Micro and Electron files, gzipped or not, read, write | Initial release |
| [`format198x-amstrad-cpc-bas`](crates/format198x-amstrad-cpc-bas) | Amstrad CPC BASIC 1.0 and 1.1 listings — tokenise to stored bytes, list as the CPC does | Initial release |
| [`format198x-amstrad-cpc-cassette`](crates/format198x-amstrad-cpc-cassette) | Amstrad CPC cassette files, as the CPC firmware records them — headers, checked data records, read, write | Initial release |
| [`format198x-amstrad-cpc-dsk`](crates/format198x-amstrad-cpc-dsk) | CPCEMU DSK/EDSK reading, and Amstrad CPC AMSDOS and Spectrum +3DOS disk writing | Initial release |
| [`format198x-amstrad-cpc-sna`](crates/format198x-amstrad-cpc-sna) | Amstrad CPC `.sna` snapshots, versions 1 and 2 — lossless read, write | Initial release |
| [`format198x-apple-ii-woz`](crates/format198x-apple-ii-woz) | Apple II WOZ 2 bitstream disks — lossless read, edit and write | Initial release |
| [`format198x-atari-8bit-atr`](crates/format198x-atari-8bit-atr) | Atari 8-bit ATR disk images — all boot-sector layouts, sector access, read, write | Initial release |
| [`format198x-atari-8bit-xex`](crates/format198x-atari-8bit-xex) | Atari 8-bit XEX segmented executables — ordered, zero-copy parsing | [![crates.io](https://img.shields.io/crates/v/format198x-atari-8bit-xex.svg)](https://crates.io/crates/format198x-atari-8bit-xex) |
| [`format198x-atari-st-degas`](crates/format198x-atari-st-degas) | Atari ST DEGAS and DEGAS Elite pictures, plain and compressed, with colour cycles — read | Initial release |
| [`format198x-atari-st-msa`](crates/format198x-atari-st-msa) | Atari ST `.msa` floppy archives — expand, compress | Initial release |
| [`format198x-atari-st-neochrome`](crates/format198x-atari-st-neochrome) | Atari ST NEOchrome pictures, with their colour cycle — read | Initial release |
| [`format198x-atari-st-st`](crates/format198x-atari-st-st) | Atari ST `.st` floppy images — geometry, read, write | Initial release |
| [`format198x-atari-st-ym`](crates/format198x-atari-st-ym) | YM sound-chip recordings (`.ym`), YM2 to YM6, with drums and timer effects — read | Initial release |
| [`format198x-commodore-amiga-adf`](crates/format198x-commodore-amiga-adf) | Amiga ADF floppy images (OFS/FFS) — read, write, verify | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-amiga-adf.svg)](https://crates.io/crates/format198x-commodore-amiga-adf) |
| [`format198x-commodore-amiga-amos`](crates/format198x-commodore-amiga-amos) | Saved AMOS programs — split into header, body and banks, and listed as text | Initial release |
| [`format198x-commodore-amiga-blitz`](crates/format198x-commodore-amiga-blitz) | Saved Blitz Basic 2 programs — split into lines and commands, and listed as text | Initial release |
| [`format198x-commodore-amiga-dms`](crates/format198x-commodore-amiga-dms) | Amiga DMS (Disk Masher) archives — unpack to a disk image, checksums verified | Initial release |
| [`format198x-commodore-amiga-dos`](crates/format198x-commodore-amiga-dos) | Shared AmigaDOS OFS and FFS volume writer | — |
| [`format198x-commodore-amiga-hdf`](crates/format198x-commodore-amiga-hdf) | Amiga whole-drive HDF — write a single FFS data partition | — |
| [`format198x-commodore-amiga-hunk`](crates/format198x-commodore-amiga-hunk) | AmigaDOS Hunk executables — parse and materialize fixed-base images | — |
| [`format198x-commodore-amiga-ilbm`](crates/format198x-commodore-amiga-ilbm) | Amiga IFF/ILBM images — interleaved bitplanes, ByteRun1, CAMG flags | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-amiga-ilbm.svg)](https://crates.io/crates/format198x-commodore-amiga-ilbm) |
| [`format198x-commodore-amiga-mod`](crates/format198x-commodore-amiga-mod) | ProTracker MOD modules — 31 samples, patterns, order table | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-amiga-mod.svg)](https://crates.io/crates/format198x-commodore-amiga-mod) |
| [`format198x-commodore-amiga-powerpacker`](crates/format198x-commodore-amiga-powerpacker) | Amiga PowerPacker (PP20) crunched files — decrunch | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-amiga-powerpacker.svg)](https://crates.io/crates/format198x-commodore-amiga-powerpacker) |
| [`format198x-commodore-c128-d71`](crates/format198x-commodore-c128-d71) | Commodore 1571 D71 disk images — directory, sectors, mastering with PRG files | Initial release |
| [`format198x-commodore-c64-art-studio`](crates/format198x-commodore-c64-art-studio) | C64 OCP Art Studio hires bitmaps — read, write | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-c64-art-studio.svg)](https://crates.io/crates/format198x-commodore-c64-art-studio) |
| [`format198x-commodore-c64-bas`](crates/format198x-commodore-c64-bas) | C64 BASIC V2 listings — tokenise to a PRG, list as the C64 does | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-c64-bas.svg)](https://crates.io/crates/format198x-commodore-c64-bas) |
| [`format198x-commodore-c64-crt`](crates/format198x-commodore-c64-crt) | C64 CRT cartridge images — header, `EXROM`/`GAME`, CHIP packets, read, write | Initial release |
| [`format198x-commodore-c64-d64`](crates/format198x-commodore-c64-d64) | Commodore 1541 D64 disk images — directory, sectors, mastering with PRG files | Initial release |
| [`format198x-commodore-c64-d81`](crates/format198x-commodore-c64-d81) | Commodore 1581 D81 disk images — directory, sectors, mastering with PRG files | Initial release |
| [`format198x-commodore-c64-g64`](crates/format198x-commodore-c64-g64) | Commodore 1541 G64 raw-GCR disk images — read, write | Initial release |
| [`format198x-commodore-c64-koala`](crates/format198x-commodore-c64-koala) | C64 Koala Painter multicolour bitmaps — read, write | [![crates.io](https://img.shields.io/crates/v/format198x-commodore-c64-koala.svg)](https://crates.io/crates/format198x-commodore-c64-koala) |
| [`format198x-commodore-c64-p00`](crates/format198x-commodore-c64-p00) | Commodore PC64 P00 containers — read, write | Initial release |
| [`format198x-commodore-c64-prg`](crates/format198x-commodore-c64-prg) | Commodore PRG program files — read, write | Initial release |
| [`format198x-commodore-c64-t64`](crates/format198x-commodore-c64-t64) | C64 T64 tape containers — read, write | Initial release |
| [`format198x-commodore-c64-tap`](crates/format198x-commodore-c64-tap) | Commodore TAP datasette pulse images — read, write | Initial release |
| [`format198x-commodore-cassette`](crates/format198x-commodore-cassette) | Commodore 64 cassette programs, as the KERNAL records them — headers, both copies of each block, read, write | Initial release |
| [`format198x-commodore-vic-20-crt`](crates/format198x-commodore-vic-20-crt) | VIC-20 CRT and raw cartridge images — read, write | Initial release |
| [`format198x-deflate`](crates/format198x-deflate) | DEFLATE with its zlib and gzip wrappers — inflate and deflate, checksums verified, `no_std` | Initial release |
| [`format198x-dragon-data-dragon-bin`](crates/format198x-dragon-data-dragon-bin) | DragonDOS BIN machine-code files — read, write | Initial release |
| [`format198x-dragon-data-dragon-cas`](crates/format198x-dragon-data-dragon-cas) | Dragon CAS cassette images — blocks, checksums, read, write | Initial release |
| [`format198x-dragon-data-dragon-disk`](crates/format198x-dragon-data-dragon-disk) | Dragon VDK disk images — read, write | Initial release |
| [`format198x-dragon-data-dragon-pak`](crates/format198x-dragon-data-dragon-pak) | Dragon cartridge ROMs and PC-Dragon PAK snapshots — read, write | Initial release |
| [`format198x-jupiter-ace-ace`](crates/format198x-jupiter-ace-ace) | Jupiter Ace `.ace` snapshots — RLE decode and encode | Initial release |
| [`format198x-jupiter-ace-tap`](crates/format198x-jupiter-ace-tap) | Jupiter Ace TAP tape images — blocks, headers, parity, read, write | Initial release |
| [`format198x-fat12`](crates/format198x-fat12) | FAT12 floppy images for MS-DOS, MSX and Atari ST — files and folders, read, write | Initial release |
| [`format198x-lha`](crates/format198x-lha) | LHA and LZH archives — list, unpack, checksums verified | Initial release |
| [`format198x-mattel-aquarius-caq`](crates/format198x-mattel-aquarius-caq) | Mattel Aquarius `.caq` cassette images — BASIC programs and arrays, read, write | Initial release |
| [`format198x-memotech-mtx-mtx`](crates/format198x-memotech-mtx-mtx) | Memotech MTX `.mtx` tape images and `.RUN` programs — read, write | Initial release |
| [`format198x-microsoft-msx-bas`](crates/format198x-microsoft-msx-bas) | MSX BASIC listings — tokenise to stored bytes, list as the MSX does | Initial release |
| [`format198x-microsoft-msx-cassette`](crates/format198x-microsoft-msx-cassette) | MSX cassette files, as the BIOS records them, and `.cas` images — read, write | Initial release |
| [`format198x-nintendo-famicom-fds`](crates/format198x-nintendo-famicom-fds) | Famicom Disk System `.fds` images — sides, blocks, read, write | Initial release |
| [`format198x-nintendo-game-boy-cartridge`](crates/format198x-nintendo-game-boy-cartridge) | Game Boy and Game Boy Color cartridge headers — every documented type, header and global checksums | Initial release |
| [`format198x-nintendo-nes-ines`](crates/format198x-nintendo-nes-ines) | NES iNES and NES 2.0 ROM files — header, trainer, PRG and CHR ROM, read, write | Initial release |
| [`format198x-nintendo-nes-tiles`](crates/format198x-nintendo-nes-tiles) | NES CHR patterns, nametables, attributes and palette uploads — read, write | Initial release |
| [`format198x-nintendo-snes-sfc`](crates/format198x-nintendo-snes-sfc) | Super NES and Super Famicom cartridge images — internal header, checksum, read, write | Initial release |
| [`format198x-snk-neo-geo-romset`](crates/format198x-snk-neo-geo-romset) | Neo Geo named cartridge ROM files — region decoding and canonical writing | Initial release |
| [`format198x-sega-master-system-tiles`](crates/format198x-sega-master-system-tiles) | Sega Master System Mode 4 patterns and name-table entries — read, write | Initial release |
| [`format198x-sinclair-zx-spectrum-bas`](crates/format198x-sinclair-zx-spectrum-bas) | ZX Spectrum BASIC listings — tokenise to stored bytes, list as the 48K ROM does | [![crates.io](https://img.shields.io/crates/v/format198x-sinclair-zx-spectrum-bas.svg)](https://crates.io/crates/format198x-sinclair-zx-spectrum-bas) |
| [`format198x-sinclair-zx-spectrum-mdr`](crates/format198x-sinclair-zx-spectrum-mdr) | ZX Spectrum `.mdr` Microdrive cartridges — sectors, checksums, read, write | Initial release |
| [`format198x-sinclair-zx-spectrum-rzx`](crates/format198x-sinclair-zx-spectrum-rzx) | ZX Spectrum RZX input recordings — blocks in order, frame streams, zlib payloads, read, write | Initial release |
| [`format198x-sinclair-zx-spectrum-scr`](crates/format198x-sinclair-zx-spectrum-scr) | ZX Spectrum SCR screen dumps — read, write | [![crates.io](https://img.shields.io/crates/v/format198x-sinclair-zx-spectrum-scr.svg)](https://crates.io/crates/format198x-sinclair-zx-spectrum-scr) |
| [`format198x-sinclair-zx-spectrum-sna`](crates/format198x-sinclair-zx-spectrum-sna) | ZX Spectrum `.sna` snapshots — 48K and 128K, read, write | Initial release |
| [`format198x-sinclair-zx-spectrum-szx`](crates/format198x-sinclair-zx-spectrum-szx) | ZX Spectrum `.szx` snapshots — lossless chunk container, state chunks, compressed pages, read, write | Initial release |
| [`format198x-sinclair-zx-spectrum-tap`](crates/format198x-sinclair-zx-spectrum-tap) | ZX Spectrum TAP tape images — read, write, block parity | [![crates.io](https://img.shields.io/crates/v/format198x-sinclair-zx-spectrum-tap.svg)](https://crates.io/crates/format198x-sinclair-zx-spectrum-tap) |
| [`format198x-sinclair-zx-spectrum-z80`](crates/format198x-sinclair-zx-spectrum-z80) | ZX Spectrum `.z80` snapshots — versions 1 to 3, ED ED compression, read, write | Initial release |
| [`format198x-sinclair-zx80-o`](crates/format198x-sinclair-zx80-o) | Sinclair ZX80 `.o` tape images — read, write | Initial release |
| [`format198x-sinclair-zx81-p`](crates/format198x-sinclair-zx81-p) | Sinclair ZX81 `.p` tape images — read, write | Initial release |
| [`format198x-specnext-zx-spectrum-next-nex`](crates/format198x-specnext-zx-spectrum-next-nex) | ZX Spectrum Next `.nex` programs, V1.0 to V1.3 — lossless read, write | Initial release |
| [`format198x-spectravideo-svi-cas`](crates/format198x-spectravideo-svi-cas) | Spectravideo SVI CAS cassette images — marker-delimited blocks | [![crates.io](https://img.shields.io/crates/v/format198x-spectravideo-svi-cas.svg)](https://crates.io/crates/format198x-spectravideo-svi-cas) |
| [`format198x-tangerine-oric-tap`](crates/format198x-tangerine-oric-tap) | Oric TAP tape images — headers, names, addresses, and concatenated files | [![crates.io](https://img.shields.io/crates/v/format198x-tangerine-oric-tap.svg)](https://crates.io/crates/format198x-tangerine-oric-tap) |
| [`format198x-tzx`](crates/format198x-tzx) | Shared TZX/CDT block stream — lossless decode and encode | [![crates.io](https://img.shields.io/crates/v/format198x-tzx.svg)](https://crates.io/crates/format198x-tzx) |

New formats start here. One that began inside another project moves here once
something else needs it. Emu198x's format layouts all move here regardless; see
[`decisions/emu198x-layouts-graduate-together.md`](decisions/emu198x-layouts-graduate-together.md).

## Conventions

- **Org-prefixed, normally system-namespaced names** — `format198x-{manufacturer}-{system}-{format}`.
  The `format198x-` prefix says which org publishes the crate, because a registry
  entry has no folder to sit in; the rest is system-namespaced because retro
  extensions collide across machines (ADF, DSK, TAP).
  A standard genuinely shared byte-for-byte by multiple systems may instead
  use `format198x-{standard}`; TZX/CDT is the first such case.
- **Dependency-free** — `core`/`std` only; pure byte-layout code. The one
  exception is the family's own `format198x-deflate`, which the crates whose
  files hold DEFLATE data (UEF, SZX, RZX) depend on; see
  [`decisions/shared-deflate-crate.md`](decisions/shared-deflate-crate.md).
- **Deterministic** — the same inputs always produce identical bytes.
- **Panic-free reads** — malformed input yields a typed error, never a panic.

## Evidence levels

Every crate stands at an evidence level, from 0 (graduated) to 3 (stable,
which is what 1.0 means), defined in
[`decisions/format-maturity-levels.md`](decisions/format-maturity-levels.md).
`levels.toml` records each crate's level and the evidence it rests on.
`scripts/levels.py --check` holds the file to the rules: a crate above 0 needs
evidence and a reference check, one above 1 a decision record naming its period
authority. It also checks `levels.json`, the copy the site reads, is current;
`--write` regenerates it. CI's **Evidence levels** job runs the check.

## What a read and write preserves

[`docs/preservation.md`](docs/preservation.md) records, for the formats we use
most, what survives being read and written back, and what is refused.

## Reference validation

Some crates are checked against an independent implementation of their
format, in both directions where the format has two: their encoder with our
decoder, and our encoder with their decoder. `scripts/check-reference.py`
runs every such check and prints a JSON evidence record: each check's result
and direction, the tool's version and binary SHA-256, the hashes of any
inputs it generated, and the Git revision. `--strict` makes a missing tool a
failure rather than a skip.

CI's **Reference checks** job installs the tools and runs it with `--strict`
on each pull request and push to `main`, and shows the record in the run
summary. A missing tool there fails the job, so a green run means every
comparison actually ran. These checks are the evidence for level 1 in
[`decisions/format-maturity-levels.md`](decisions/format-maturity-levels.md).

| Check | Crate | Tool | Direction |
|---|---|---|---|
| `ilbm-decode`, `ilbm-encode` | Amiga ILBM | Netpbm (`ppmtoilbm`, `ilbmtoppm`) | each way |
| `adf-read`, `adf-write` | Amiga ADF | amitools' `xdftool` (`fsck` and `read` for our disks) | each way |
| `hdf-write` | Amiga HDF | amitools 0.10.2 (`rdbtool` and `xdftool`) | ours to theirs |
| `d64` | C64 D64 | VICE `c1541` | both |
| `mod-encode` | Amiga MOD | OpenMPT (`openmpt123`) and `xmp`, which only read MOD | ours to theirs; see `decisions/commodore-amiga-mod.md` |
| `c64-bas`, `c64-bas-list`, `c64-bas-question-mark` | C64 BASIC | VICE `petcat` (`?` asserted as the documented difference) | each way |
| `d71` | C128 D71 | VICE `c1541` | both |
| `d81` | C64 D81 | VICE `c1541` | both |
| `msa` | Atari ST MSA | Hatari `hmsa`, over three synthetic `.st` images the runner generates | both |
| `tap-list`, `tap-convert` | Spectrum TAP | Fuse's `tzxlist` and `tapeconv` (libspectrum) | each way |
| `tzx-list`, `tzx-convert` | TZX | Fuse's `tzxlist` and `tapeconv` (libspectrum) | each way |
| `sna-dump`, `sna-convert` | Spectrum SNA | Fuse's `snapdump` and `snapconv` (libspectrum) | each way |
| `z80-dump`, `z80-modes`, `z80-convert` | Spectrum Z80 | Fuse's `snapdump` and `snapconv` (libspectrum); `snapdump` also reads the same version 1 and 2 files as this crate, and every hardware mode | each way |
| `szx-dump`, `szx-convert` | Spectrum SZX | Fuse's `snapdump` and `snapconv` (libspectrum) | each way |
| `rzx-dump`, `rzx-inflate`, `rzx-convert` | Spectrum RZX | Fuse's `rzxdump`, `rzxtool` and `snapdump` (libspectrum) | each way |
| `bas-list`, `bas-zmakebas` | Spectrum BASIC | Fuse's `listbasic` (libspectrum) against captured ROM LIST output; `zmakebas` | each way |
| `deflate-decode`, `deflate-encode` | DEFLATE | CPython's `zlib` and `gzip` | each way |
| `lha` | LHA | Lhasa (`lha`), over archives the tests write; both read, because neither writes | theirs beside ours |
| `degas`, `neochrome` | Atari ST DEGAS and NEOchrome | Netpbm's `pi1toppm`, `pc1toppm`, `pi3topbm` and `neotoppm`, over files the tests write | theirs beside ours |

To run them locally, install the tools and Python 3.11 or later, then:

```sh
python3 scripts/check-reference.py --strict
```

Use `--check NAME` or `--crate CRATE` (without the `format198x-` prefix) to
select checks; the rest are recorded as `not_run`. Every check uses public,
generated inputs.

### Private corpora

Some checks need real media this repository never commits, so they run only
where the media is, never in public CI. `scripts/check-corpus.py` runs them
and prints the same kind of JSON record. It identifies each fixture by
SHA-256, or a directory by a manifest hash over its files, never by local
path. It also keeps what the test reported, such as how many modules
round-tripped.

| Check | Fixture variable | What it needs |
|---|---|---|
| `pp20` | `FORMAT198X_PP20_ADF_FIXTURE` | The Gathering '92 music disk ADF (Disk 1 of 3) |
| `mod` | `MOD198X_CORPUS` | A directory of real ProTracker-family modules |
| `wb30` | `FORMAT198X_WB30_ADF_FIXTURE` | Commodore's Workbench 3.0 Workbench disk (Disk 2 of 6), which is `DOS\3` |
| `lha` | `FORMAT198X_LHA_CORPUS` | A directory of real `.lha` archives, and Lhasa |
| `degas` | `FORMAT198X_DEGAS_CORPUS` | A directory of real `.pi1` to `.pc3` pictures, and Netpbm |
| `neochrome` | `FORMAT198X_NEOCHROME_CORPUS` | A directory of real `.neo` pictures, and Netpbm |

```sh
FORMAT198X_PP20_ADF_FIXTURE=/path/to/disk.adf MOD198X_CORPUS=/path/to/modules \
    python3 scripts/check-corpus.py --strict
```

Without `--strict`, an unset fixture is recorded as `skipped`. The runner sets
`FORMAT198X_REQUIRE_FIXTURES`, which makes the tests themselves fail rather than
skip when their fixture is missing. Running the ignored tests directly with
`cargo test -- --ignored` still skips quietly.

### Evidence in release notes

A release note that claims a check against a reference tool or real media
links its evidence: the CI run for a reference check, or a strict local
record, from a clean checkout, for a private corpus. A green CI run alone
does not show that a corpus check ran.

## Licence

Each package names its own. We're moving them from GPL-2.0-or-later to
MIT OR Apache-2.0, one at a time, as each one's code is checked for anything
borrowed. [`docs/provenance.md`](docs/provenance.md) records the checks.

[198x]: https://github.com/format198x
