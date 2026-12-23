# What the core formats preserve, lose and refuse

This page records what happens when a crate reads a file and writes it back.
[Issue #60](https://github.com/format198x/format198x/issues/60) asks for it,
for the eight formats we use most. PRG, SCR, Koala and iNES are done. ADF,
TAP, SNA and ILBM are still to do.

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

No independent tool has been compared with these four crates, which is what
level 0 means.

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

## Details worth knowing

- **PRG** does not judge whether a file could be loaded. `end_address` wraps
  at `$FFFF`, as its documentation says.
- **Koala** keeps the upper half of each colour RAM byte, which the C64
  ignores.
- **iNES** has two ways to write. `InesImage::to_bytes` keeps the whole file.
  `encode` builds a new one from parts, so it drops the VS System bit, the PRG
  RAM count, the PAL bit and anything after the CHR ROM.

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

The real NES files are a private collection, mostly modern test ROMs, so they
say little about old dumps. It holds 916 files, of which 335 are different.
The SHA-256 of their sorted SHA-256 list, one per line with repeats, is
`aeb58f1312c51fa927de0ba1a569f84814282e4a17f6eeebae8aa76b01cc83ad`. To run the
same check on your own files:

```sh
FORMAT198X_NES_CORPUS_DIR=/path/to/files \
  cargo test -p format198x-nintendo-nes-ines --test corpus -- --ignored --nocapture
```
