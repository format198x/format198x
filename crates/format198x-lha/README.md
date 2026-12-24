# format198x-lha

List and unpack **LHA** archives (`.lha`, `.lzh`) in Rust. It has no
dependencies, needs only `core` and `alloc`, and returns an error rather than
panicking on a damaged file.

LHA was the usual way to pack files on the Amiga, and common in Japan and on
the Atari ST. Haruyasu Yoshizaki wrote it, first as LHarc.

## Unpack an archive

```rust,no_run
use format198x_lha::Archive;

let bytes = std::fs::read("Tunes.lha")?;
let archive = Archive::parse(&bytes)?;
for file in &archive.members {
    let name = String::from_utf8_lossy(&file.path);
    println!("{name}: {} bytes, {}", file.size, file.method);
    // Refuse anything that would unpack to more than 16 MB.
    let contents = file.unpack(16 << 20)?;
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

`parse` reads the headers and unpacks nothing, so listing a big archive is
quick. `members` does the same one file at a time, and keeps the files before
any damage.

## What it reads

| | |
|---|---|
| **Headers** | Levels 0, 1 and 2, with their checksums verified |
| **Stored** | `-lh0-`, `-lz4-` |
| **Packed** | `-lh1-` (LHarc), `-lh4-`, `-lh5-`, `-lh6-`, `-lh7-` |
| **Folders** | `-lhd-` |

A file packed any other way is still listed, and unpacking it gives an error
that names the method. It does not write archives.

## Before you write files to disk

- **Paths are only claims.** An archive can hold `../../somewhere` or
  `/etc/passwd`. `safe_path` gives a path only if it stays inside the folder
  you unpack into.
- **Sizes are only claims.** `unpack` takes a limit, and checks it first.
- **Names have no stated character set.** They are bytes: Latin-1 from an
  Amiga, often Shift JIS from Japan.

## Notes

- Files from a Mac are often wrapped in MacBinary. They come out as stored,
  wrapper included, because that is what the archive's CRC covers.
- LHARK, a later program, used the name `-lh7-` for a method of its own. Those
  files fail as damaged.

## Sources

The header layouts follow Masaru Oki's `header.doc` (2 March 1992),
distributed with LHa for UNIX, which quotes Yoshizaki's own `lhx.doc`. The
`-lh5-` family is the scheme of Haruhiko Okumura's `ar` archiver, and `-lh1-`
that of the LZHUF program by Okumura and Yoshizaki. The code was written for
this crate.

[Lhasa](https://github.com/fragglet/lhasa) by Simon Howard is the independent
check: on every change, both unpack the same archives and must agree.

## Licence

GPL-2.0-or-later.
