# What the core formats preserve, lose and refuse

This page records what happens when a crate reads a file and writes it back.
[Issue #60](https://github.com/format198x/format198x/issues/60) asks for it,
for the eight formats we use most.

An evidence level ([`levels.toml`](../levels.toml)) says whether something
outside a crate agrees with it. This page asks a different question: whether
anything goes missing without the caller being told.

- **Pass:** the check ran and nothing was lost silently.
- **Fail:** something is lost or misread silently. The row links its issue.
- **Skipped:** the check exists but was not run.
- **Unknown:** nobody has checked.

## Results

Checked on 2026-12-23.

| Format | Crate version | Level | Check | Result | Rests on |
|---|---|---|---|---|---|
| PRG | 0.1.0 | 0 | Every byte survives a read and write | Pass | Our tests |
| PRG | 0.1.0 | 0 | Short files are refused | Pass | Our tests |
| PRG | 0.1.0 | 0 | Period files | Unknown | |
| SCR | 0.1.1 | 0 | Every byte survives a read and write | Pass | Our tests |
| SCR | 0.1.1 | 0 | Other screen sizes are refused | Pass | Our tests |
| SCR | 0.1.1 | 0 | Period files | Unknown | |
| Koala | 0.1.1 | 0 | Every byte survives a read and write, or is refused | Pass | Our tests |
| Koala | 0.1.1 | 0 | Other lengths are refused | Pass | Our tests |
| Koala | 0.1.1 | 0 | Period files | Unknown | |
| iNES and NES 2.0 | 0.1.1 | 0 | Every byte survives `parse` and `to_bytes`, or is refused | Pass | Our tests |
| iNES and NES 2.0 | 0.1.1 | 0 | 335 different real files write back unchanged | Pass | Local files, not in CI |
| iNES and NES 2.0 | 0.1.1 | 0 | Rebuilding with `encode` says what it drops | Pass since 0.1.1 ([#242](https://github.com/format198x/format198x/issues/242)) | Our tests |
| iNES | 0.1.1 | 0 | Text left in an old header is not read as a mapper number | Pass since 0.1.1 ([#241](https://github.com/format198x/format198x/issues/241)) | NESdev wiki, "iNES" |
| TAP | 0.4.0 | 2 | Every byte survives a read and write, or is refused, apart from zero-length entries | Pass | Our tests |
| TAP | 0.3.0 | 2 | Real tapes write back unchanged, and agree with Fuse's `tzxlist` | Pass, not re-run here | [Decision record](../decisions/sinclair-zx-spectrum-tap.md#the-corpus) |
| TAP | 0.4.0 | 2 | Every name survives the header reader | Pass since 0.4.0 ([#247](https://github.com/format198x/format198x/issues/247)) | Our tests, and 5,448 headers on 1,892 local tapes, 117 of them with graphics or keywords in the name |
| TAP | 0.4.0 | 2 | A block too long for the format is refused | Pass since 0.4.0 ([#248](https://github.com/format198x/format198x/issues/248)) | Our tests |
| SNA | 0.2.0 | 2 | Every header byte survives, apart from the unused interrupt bits | Pass | Our tests |
| SNA | 0.2.0 | 2 | Memory and the 128K fields survive | Pass | Our tests |
| SNA | 0.2.0 | 2 | Damaged files are refused | Pass | Our tests |
| SNA | 0.2.0 | 2 | Real snapshots survive a write and read, and agree with Fuse's `snapdump` | Pass, not re-run here | [Decision record](../decisions/sinclair-zx-spectrum-sna.md#the-corpus) |
| ILBM | 0.1.3 | 1 | The image, palette, viewmode and pixel aspect survive | Pass | Our tests |
| ILBM | 0.1.4 | 1 | The documentation lists everything that is dropped | Pass since 0.1.4 ([#250](https://github.com/format198x/format198x/issues/250)) | Our tests |
| ILBM | 0.1.3 | 1 | Period files | Unknown | |
| ADF | 0.3.10 | 2 | Opening a disk to change it changes nothing | Pass | Our tests |
| ADF | 0.3.10 | 2 | Replacing a file leaves the others alone | Pass | Our tests |
| ADF | 0.3.11 | 2 | Replacing a file says what it drops | Pass since 0.3.11 ([#249](https://github.com/format198x/format198x/issues/249)) | Our tests |
| ADF | 0.3.10 | 2 | Changing a period disk | Unknown | |

Level 0 means no independent tool has been compared with the crate, so PRG,
SCR, Koala and iNES rest on our own reading of the format.

## Variants

| Format | Read and written | Refused | Error |
|---|---|---|---|
| PRG | Any file of two bytes or more, including one too long to load | Under two bytes | `TooShort` |
| SCR | 6,912 bytes: bitmap and attributes | Every other length, including bitmap only (6,144), ULAplus (6,976) and Timex high colour and high resolution (12,288 and 12,289) | `WrongLength` |
| Koala | 10,003 bytes with load address `$6000` | Every other length | `WrongLength` |
| | | Any other load address | `BadMagic` |
| iNES and NES 2.0 | Both headers, with or without a trainer and trailing data | Under 16 bytes | `TooShort` |
| | | No `NES` and `$1A` at the start | `BadMagic` |
| | | A header that asks for more ROM than the file holds | `Truncated`, or an overflow error |
| TAP | Any run of blocks, with any flag and any parity byte, right or wrong | A block that runs past the end of the file | `Truncated` |
| | | One byte left over at the end | `TrailingByte` |
| | | On writing, a block over 65,535 bytes with its flag and parity | `BlockTooLong` |
| SNA | 48K, and 128K with any paged bank | Under 49,179 bytes | `TooShort` |
| | | 128K fields or banks missing | `TruncatedExtension` |
| | | Bytes after a 128K snapshot | `TrailingData` |
| | | Two different copies of the paged bank | `DuplicateBankDiffers` |
| ILBM | 1 to 8 planes, up to 4,096 by 4,096 pixels, with or without ByteRun1 | More planes, other compression, or an empty image | `Unsupported` |
| | | Larger images | `DimensionsTooLarge` |
| | | Damaged or incomplete files | `BadMagic`, `Truncated`, `MissingChunk` or `Corrupt` |
| ADF | Double and high density; OFS and FFS, including international volumes, which are read and changed but not created | Directory-cache and long-name volumes (`DOS\4` to `DOS\7`) | `UnsupportedFilesystem` |
| | | IPF, DMS, zip and gzip files | `UnsupportedContainer` |

## Details worth knowing

- **PRG** does not judge whether a file could be loaded. `end_address` wraps
  at `$FFFF`, as its documentation says.
- **Koala** keeps the upper half of each colour RAM byte, which the C64
  ignores.
- **iNES** has two ways to write. `InesImage::to_bytes` keeps the whole file.
  `encode` builds a new one from parts, so it drops the VS System bit, the PRG
  RAM count, the PAL bit and anything after the CHR ROM.
- **TAP** drops zero-length entries, as `encode`'s documentation says.
  Header names keep every byte; those above `$7F` are Spectrum graphics and
  keywords, not Unicode text.
- **SNA** keeps one bit of the interrupt byte, IFF2, and clears the rest, as
  `encode`'s documentation says.
- **ILBM** keeps the image and not the file. Colour cycling, hotspots, text,
  masks and any other chunk are dropped. The crate documentation has the list.
- **ADF** changes a disk in place. A replaced file is a new file, so its old
  comment, date and protection bits go.

## Repeating the checks

The checks marked "Our tests" make their own input, listed in each crate's
`tests/preservation.rs`, and run in CI:

```sh
cargo test --test preservation
```

The check for text in an old iNES header is with that crate's reader tests:

```sh
cargo test -p format198x-nintendo-nes-ines --test parse
```

The decision records for TAP and SNA say how to repeat their comparisons with
Fuse on real files.

The TAP header result comes from 1,908 different local `.tap` files, mostly
test programs and home-written software. Of those, 1,892 are Spectrum tapes.
The other 16 are C64 tapes, other formats or files damaged on purpose, and are
refused. The SHA-256 of the sorted list of their SHA-256s, one per line, is
`f2368187cd21f581992b2f1d3cc2bab36a84d50eb2e667891af78fbf5773c68e`. To run the
same check on your own files:

```sh
FORMAT198X_SPECTRUM_TAP_CORPUS=/path/to/files \
  cargo test -p format198x-sinclair-zx-spectrum-tap --test preservation -- --ignored --nocapture
```

The real NES files are a private collection, mostly modern test ROMs, so they
say little about old dumps. It holds 916 files, of which 335 are different.
The SHA-256 of their sorted SHA-256 list, one per line with repeats, is
`aeb58f1312c51fa927de0ba1a569f84814282e4a17f6eeebae8aa76b01cc83ad`. To run the
same check on your own files:

```sh
FORMAT198X_NES_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-nintendo-nes-ines --test corpus -- --ignored --nocapture
```
