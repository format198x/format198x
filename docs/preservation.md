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
| PRG | 0.1.0 | 0 | 2,567 different period files write back unchanged | Pass | Local files, not in CI |
| SCR | 0.1.1 | 0 | Every byte survives a read and write | Pass | Our tests |
| SCR | 0.1.1 | 0 | Other screen sizes are refused | Pass | Our tests |
| SCR | 0.1.1 | 0 | 210 different period screens write back unchanged | Pass | Local files, not in CI |
| Koala | 0.1.1 | 0 | Every byte survives a read and write, or is refused | Pass | Our tests |
| Koala | 0.1.1 | 0 | Other lengths are refused | Pass | Our tests |
| Koala | 0.1.1 | 0 | 23 different period pictures write back unchanged | Pass | Local files, not in CI |
| Art Studio | 0.1.1 | 0 | The picture survives a read and write | Pass | Our tests |
| Art Studio | 0.1.1 | 0 | Other lengths and load addresses are refused | Pass | Our tests |
| Art Studio | 0.1.1 | 0 | 2 different real pictures survive a read and write | Pass, but two is thin evidence | Local files, not in CI |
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
| ILBM | 0.1.4 | 1 | The pixels, palette and viewmode of 698 different period pictures survive | Pass | Local files, not in CI |
| ADF | 0.3.10 | 2 | Opening a disk to change it changes nothing | Pass | Our tests |
| ADF | 0.3.10 | 2 | Replacing a file leaves the others alone | Pass | Our tests |
| ADF | 0.3.11 | 2 | Replacing a file says what it drops | Pass since 0.3.11 ([#249](https://github.com/format198x/format198x/issues/249)) | Our tests |
| ADF | 0.3.12 | 2 | Replacing a file on 210 different period disks leaves the rest alone | Pass since 0.3.12 ([#261](https://github.com/format198x/format198x/issues/261), [#262](https://github.com/format198x/format198x/issues/262)) | Local files, not in CI |
| ADF | 0.3.13 | 2 | Names in ISO-8859-1 are written as AmigaDOS stores them | Pass since 0.3.13 ([#268](https://github.com/format198x/format198x/issues/268)) | amitools, both ways, in CI; and 113 files with accented names replaced on 15 Commodore system disks, not in CI |
| ADF | 0.3.14 | 2 | On an 82-cylinder image, files read as amitools reads them, and a change leaves the last two cylinders alone | Pass since 0.3.14 ([#267](https://github.com/format198x/format198x/issues/267)) | Our tests, and 18 sound magazine disks, not in CI |
| ADF | 0.3.12 | 2 | A change that fails leaves the disk as it was | Pass since 0.3.12 ([#263](https://github.com/format198x/format198x/issues/263)) | Our tests |
| D64, D71, D81 | 0.2.0 | 1 | The first program on 321 different real disks is the one `c1541` reads | Pass | VICE's `c1541`, on local files, not in CI |
| D64, D71, D81 | 0.2.0 | 1 | Names keep every character | Pass since 0.2.0 ([#277](https://github.com/format198x/format198x/issues/277)) | Our tests, and 4,234 names on 361 local disks compared with the raw bytes, not in CI |
| D64, D71, D81 | 0.2.0 | 1 | Every directory entry is listed | Pass since 0.2.0 ([#278](https://github.com/format198x/format198x/issues/278)) | Our tests, and the same disks, which have 82 entries with no data |
| D64 | 0.2.0 | 1 | 40-track images are read and written | Pass since 0.2.0 ([#279](https://github.com/format198x/format198x/issues/279)) | Our tests, and one local disk, not in CI |
| G64 | 0.2.0 | 0 | Every track of 118 different real disks survives a write and read | Pass | Local files, not in CI |
| T64 | 0.2.1 | 0 | Files written by C64S are read | Pass since 0.2.1 ([#275](https://github.com/format198x/format198x/issues/275)) | Our tests, and 234 different local files, not in CI |
| T64 | 0.3.0 | 0 | Names keep every character | Pass since 0.3.0 ([#277](https://github.com/format198x/format198x/issues/277)) | Our tests, and 387 names in 234 local files compared with the raw bytes, not in CI |
| C64 TAP | 0.3.0 | 0 | The pulses, machine and video standard of 161 different real tapes survive | Pass | Local files, not in CI |
| C64 TAP | 0.2.2 | 0 | A C16 image keeps its signature | Pass since 0.2.2 ([#276](https://github.com/format198x/format198x/issues/276)) | Our tests, and 15 local tapes, not in CI |
| C64 TAP | 0.3.0 | 0 | Version 2 images are read and written | Pass since 0.3.0 ([#280](https://github.com/format198x/format198x/issues/280)) | VICE's manual, our tests, and four local tapes, not in CI |
| CRT | 0.2.0 | 0 | 191 different real cartridges survive a write and read | Pass | Local files, not in CI |

Level 0 means no independent tool has been compared with the crate, so PRG,
SCR, Koala, Art Studio and iNES rest on our own reading of the format.

## Variants

| Format | Read and written | Refused | Error |
|---|---|---|---|
| PRG | Any file of two bytes or more, including one too long to load | Under two bytes | `TooShort` |
| SCR | 6,912 bytes: bitmap and attributes | Every other length, including bitmap only (6,144), ULAplus (6,976) and Timex high colour and high resolution (12,288 and 12,289) | `WrongLength` |
| Koala | 10,003 bytes with load address `$6000` | Every other length | `WrongLength` |
| | | Any other load address | `BadMagic` |
| Art Studio | 9,002 to 9,009 bytes with load address `$2000` | Every other length | `WrongLength` |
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
| ADF | Double and high density, and 82-cylinder double density (923,648 bytes); OFS and FFS, including international volumes, which are read and changed but not created | Directory-cache and long-name volumes (`DOS\4` to `DOS\7`) | `UnsupportedFilesystem` |
| | | IPF, DMS, zip and gzip files | `UnsupportedContainer` |
| | | Any other size | `Corrupt` |
| | | On writing, a disk whose bitmap is marked invalid, missing or damaged | `Corrupt` |
| | | On writing, a name over 30 characters, or with a character outside ISO-8859-1 | `InvalidName` |

## Details worth knowing

- **PRG** does not judge whether a file could be loaded. `end_address` wraps
  at `$FFFF`, as its documentation says.
- **Koala** keeps the upper half of each colour RAM byte, which the C64
  ignores.
- **Art Studio** drops the seven bytes after the screen RAM and writes zeros
  there, as `encode`'s documentation says. They hold no picture. One of the two
  real files has `$FC` in the first of them.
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
- **ADF** reads the filesystem from the first 80 cylinders, whatever the image
  holds, because that is what AmigaDOS mounts. amitools refuses an 82-cylinder
  image, so it was given the first 80 cylinders to compare: all 1,060 files
  matched.
- **ADF** changes a disk in place. A replaced file is a new file, so its old
  comment, date and protection bits go. A change that fails puts every byte
  back.

- **G64** keeps every track, but not the filler between tracks or the block of
  mastering data that KryoFlux's DTC adds. Three of the 118 files have one.
- **D64, D71, D81 and T64** names hold one character per PETSCII byte. Unshifted
  letters, digits and most punctuation are ASCII; shifted letters are U+00C1 to
  U+00DA. Only the padding is dropped: `$A0` on disks and spaces on T64.
- **C64 TAP** keeps the pulses and not the bytes. A short pulse stored in the
  long form is written in the short form, and anything after the declared
  length is dropped.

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

### Period files

These came from C64, C128, C16, VIC-20, Spectrum and Amiga files in private
collections, so the files are not published. The collections hold some later
work as well as period releases. Each test runs on any folder:

```sh
FORMAT198X_PRG_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-prg --test corpus -- --ignored --nocapture
FORMAT198X_SCR_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-sinclair-zx-spectrum-scr --test corpus -- --ignored --nocapture
FORMAT198X_KOALA_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-koala --test corpus -- --ignored --nocapture
FORMAT198X_ART_STUDIO_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-art-studio --test corpus -- --ignored --nocapture
FORMAT198X_ILBM_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-amiga-ilbm --test corpus -- --ignored --nocapture
FORMAT198X_ADF_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-amiga-adf --test corpus -- --ignored --nocapture
FORMAT198X_D64_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-d64 --test corpus -- --ignored --nocapture
FORMAT198X_D71_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c128-d71 --test corpus -- --ignored --nocapture
FORMAT198X_D81_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-d81 --test corpus -- --ignored --nocapture
FORMAT198X_G64_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-g64 --test corpus -- --ignored --nocapture
FORMAT198X_T64_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-t64 --test corpus -- --ignored --nocapture
FORMAT198X_C64_TAP_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-tap --test corpus -- --ignored --nocapture
FORMAT198X_CRT_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-commodore-c64-crt --test corpus -- --ignored --nocapture
```

| Format | Different files | Checked | SHA-256 of the sorted SHA-256 list, one per line |
|---|---|---|---|
| PRG | 2,568 | 2,567 | `275b14b4b9997135c8087b6f1640b95bf318f68fc848758b549bd48dbcd455a6` |
| SCR | 210 | 210 | `558e5fa6a41fe0e47f96b87c6fe28df4fd7c1735cc238f10b0e80c0c4f938be1` |
| Koala | 39 | 23 | `411085f11176942297bf869625f75ca6507f73139ebacf4bcaae7fba92bf7bbc` |
| Art Studio | 2 | 2 | `8a88cf507c85d4f557559b7bcf6a3a98463063a65bfa389d1ed905534675abdc` |
| ILBM | 701 | 698 | `5fb158ee835a404ffb23b658da15ff909c3ace682d10d3ed9c46aedf53049145` |
| ADF | 297 | 210 | `2310676f0817fbd00ca7bfa874bb6c7c9408b9e3c6fb6e26f24715921830ceb2` |
| D64 | 310 | 278 | `08dbb424dd7021a121377c6604e88300507bbaddb5a16473ce493734b3cec20c` |
| D71 | 28 | 20 | `57c8925fbd94bd50655822e2bec40a0cce62aa29cfdc0e7ed09d76684087b005` |
| D81 | 28 | 23 | `51e6fb05f306aeae65821cb6ed815701a2e77f1711658d9c28f939aea7eb628d` |
| G64 | 118 | 118 | `6cf12bef30d84a3b7377d26b08b2f8aad1981c92e5790947be2432e3fbae8606` |
| T64 | 234 | 234 | `2b66aec57bd4e2badedb17cfc0c2a9077d2d2c2aa2662fe9952b0eca8312e4f5` |
| C64 TAP | 170 | 161 | `1b20d93afd0e38abbe6dc74fe30615f80786b7e5094e32c68505bd34cb8eb08d` |
| CRT | 200 | 191 | `e1316e8ef3ef56f8e195d2288a85509b8e3e456b31d894e33bc3477307855533` |

The files that were not checked:

- **PRG:** one is empty.
- **SCR:** none. They were taken from tapes, as 6,912-byte blocks saved from
  the address of the screen, so this says nothing about other screen sizes.
- **Koala:** 16 have the right length but load at `$9000`, `$4400` or `$2000`.
  Candidates were chosen by length, so these may be other programs' files.
- **Art Studio:** none. They are the only two found on 2,506 images of C64
  graphics and drawing-program disks. The one other file of a matching length
  loads at `$0801`, where BASIC programs start.
- **ILBM:** three hold compressed rows that do not fit the picture's width.
- **ADF:** 54 are refused: 23 for their size (21 of them 82-cylinder images, accepted since
  0.3.14),
  21 have no valid root block, 6 use a directory cache and 4 are not AmigaDOS
  disks. Another 33 already had faults that `check` reports, so a change could
  not be judged.
- **D64, D71 and D81:** 40 disks do not start with a program, which is the only
  file the test compares. Another five are refused: a D81 cut short, and four
  with no valid CBM directory.
- **C64 TAP:** five are shorter than their header says, three are not TAP files
  and one holds a pulse of zero length.
- **CRT:** five are cut short, and four give a header length of 32, which VICE
  refuses too.

The ILBM test unpacks each picture itself, so it does not rely on the crate
agreeing with itself. The ADF test replaces the first, middle and last file on
each disk. It then needs `check` to find no fault, and every other file to keep
its contents, comment, date and protection bits.
