# format198x-commodore-amiga-adf

Read, write, and verify Commodore Amiga **ADF** disk images in Rust — the
floppy images an Amiga boots from. Dependency-free (`core`/`std` only),
deterministic, and panic-free on malformed input.

It handles both floppy filesystems (**OFS** and **FFS**) on both densities
(880 KB DD and 1.76 MB HD), arbitrary file and directory trees of any size,
bootable and plain data disks, and the read side too — `list`, `read`, and a
full checksum `verify`. Rust's existing `adflib` leaves disk *writing*
unimplemented; this crate writes byte-for-byte reproducible disks and reads
them back.

It works at **two layers**. `Image`/`ImageMut` address the raw sectors, by
cylinder/head/sector the way a drive does or by logical block the way AmigaDOS
does — what an emulator's floppy peripheral wants, and all a bootblock-only or
unformatted disk has. `Disk`, `Volume` and `DiskMut` sit on top and read and
write the OFS/FFS filesystem.

## Write a bootable disk

```rust
use format198x_commodore_amiga_adf::{master, FileSystem, Volume};

// The common case: one executable that boots straight into the program.
let adf: Vec<u8> = master(&hunk_exe, "mygame", "MyGame")?;
std::fs::write("mygame.adf", &adf)?;

// Or an arbitrary tree, bootable or a data disk:
let mut vol = Volume::new("MyDisk", FileSystem::Ofs);
vol.add_file("c/hello", &command_bytes)?;      // creates the `c` directory
vol.add_file("s/startup-sequence", b"c/hello\n")?;
vol.set_bootable(true);
let adf = vol.build()?;                          // 901,120 bytes, deterministic

// An HD floppy: same volume structure, twice the sectors per track.
let mut hd = Volume::new("BigDisk", FileSystem::Ffs);
hd.set_geometry(format198x_commodore_amiga_adf::HD);
hd.add_file("data/big", &payload)?;
let adf_hd = hd.build()?;                        // 1,802,240 bytes
```

## Address the raw sectors

```rust
use format198x_commodore_amiga_adf::{Image, ImageMut};

let image = Image::open(&adf)?;
let track = image.track(0, 0)?;        // one contiguous slice, no copying
let sector = image.sector(40, 1, 5)?;  // bounds-checked, never panics

let mut bytes = adf.clone();
let mut writable = ImageMut::open(&mut bytes)?;
writable.write_sector(40, 1, 5, &sector_bytes)?;
```

## Read an extended ADF

An extended ADF, UAE's `UAE-1ADF` or the older `UAE--ADF`, can keep a track as
the raw MFM bits read from the disk. That is how it holds a disk with a
non-standard sync word or a track of unusual length. `ExtendedAdf` reads one,
track by track.

```rust
use format198x_commodore_amiga_adf::{ExtendedAdf, ExtendedTrack};

let disk = ExtendedAdf::open(&bytes)?;
match disk.track(40, 1) {
    Some(ExtendedTrack::Sectors(sectors)) => { /* 11 sectors, 5632 bytes */ }
    Some(ExtendedTrack::Raw { sync, data, bits }) => { /* MFM, first bit first */ }
    _ => { /* unformatted, or past the end of the image */ }
}
```

It is read-only. High-density images, and raw tracks that hold more than one
revolution, are refused: I have no disk to check either against.

## Change a disk that already exists

`Volume` builds an image from nothing. `DiskMut` opens one and edits it — what
an emulator writing a save file, or a tool replacing one asset, needs.

```rust
use format198x_commodore_amiga_adf::DiskMut;

let mut disk = DiskMut::open(&mut adf)?;
disk.create_dir("saves")?;
disk.write_file("saves/game.sav", b"level 3")?;   // creates
disk.write_file("saves/game.sav", b"level 4")?;   // replaces, in place
disk.delete("saves/game.sav")?;                    // frees every block it held
println!("{} blocks free", disk.free_blocks());
```

`Volume::build` is itself expressed over `DiskMut`, so there is one
implementation of placing a file on an Amiga disk rather than two that can
drift.

## Read one back

```rust
use format198x_commodore_amiga_adf::Disk;

let disk = Disk::open(&adf)?;
assert_eq!(disk.label(), "MyDisk");
for entry in disk.list("c")? {
    println!("{} ({} bytes)", entry.name, entry.size);
}
let bytes = disk.read("c/hello")?;
disk.verify()?;   // checksums, structure, ownership, data chains, and bitmap
```

## Inspect where a file came from

`inspect` exposes the on-disk evidence behind a resolved path: every hash-table
hop, the file header and extension blocks, the pointer-table order, and — for
OFS — the independently linked data-block chain.

```rust
let provenance = Disk::open(&adf)?.inspect("S/Startup-Sequence")?;
for component in &provenance.components {
    println!("{}: header block {}", component.name, component.header_block);
}
if let Some(file) = provenance.file {
    println!("pointer-table order: {:?}", file.pointer_table_data);
    println!("OFS linked chain: {:?}", file.ofs_data_chain);
}
```

## Find out what is wrong with a disk

`verify` answers "is this disk broken?". `check` answers "what is wrong with
it?": every fault at once, including invalid structural fields, conflicting
ownership, disagreement between OFS's two file-order representations, and
whether the root-declared bitmap agrees with what is actually allocated.

```rust
let report = Disk::open(&adf)?.check();
if report.is_sound() {
    println!("sound");
} else {
    println!("{report}");   // one line per fault, with block numbers and paths
}
```

## Notes

- **OFS vs FFS.** OFS (`DOS\0`) is the default and boots on any Kickstart,
  including a bare A500/KS1.3. FFS (`DOS\1`) is denser and faster but boots only
  on **Kickstart 2.0+** — the 1.3 ROM's floppy filesystem is OFS-only. Choose
  with `Volume::new(label, FileSystem::Ffs)` or `master_fs`.
- **Deterministic.** The same inputs always produce identical bytes — dates are
  zeroed and block allocation is fixed — so committed `.adf` files are
  reproducible.
- **Panic-free reads.** `Disk` range-checks every block pointer and bounds every
  chain, so a corrupt image returns `Error::Corrupt`, never a panic.
- **Scope.** Double-density (880 KB) and high-density (1.76 MB) floppies, OFS
  and FFS. HD support was checked against images written by amitools'
  `xdftool`, not derived from the root-block formula alone. International
  volumes (`DOS\2`/`DOS\3`, as on Workbench 3.0) are read, matching names
  the way they do; the writer makes `DOS\0`/`DOS\1`. Directory-cache and
  long-name volumes (`DOS\4` to `DOS\7`) report
  `Error::UnsupportedFilesystem`. This crate handles individual floppies.
  The [HDF crate](../format198x-commodore-amiga-hdf) handles hard disk images.
- **Raw verification is limited by the format.** An ADF stores decoded sectors
  with no per-sector check data — that absence is what distinguishes it from a
  flux image like IPF. So `Image::verify` can confirm the file is an ADF of a
  known shape and nothing more; soundness is a filesystem question, answered by
  `Disk::verify`.

## Part of the 198x family

This crate powers the Amiga disk-mastering step of [Build198x], the build-tools
pipeline for the [198x] retro-computing project. The standalone `build198x-adf`
binary wraps it as a command-line tool.

## Licence

GPL-2.0-or-later. The 198x emulator/tooling family is copyleft throughout — it
composes freely with the GPL retro-computing ecosystem most Amiga tooling lives
in. If you build on this crate, your work inherits those terms.

[198x]: https://github.com/build198x
[Build198x]: https://github.com/build198x/build198x
