//! Amiga ADF disk images, in two layers.
//!
//! An ADF is a raw dump of a floppy's decoded sectors, and usually — but not
//! always — an AmigaDOS filesystem written across them. This crate models both,
//! because a consumer needs one or the other and rarely both:
//!
//! - **The raw layer.** [`Image`] and [`ImageMut`] address the sectors
//!   themselves, by cylinder/head/sector the way a drive does or by logical
//!   block the way AmigaDOS does — the same bytes, two names. [`Geometry`] is
//!   the shape they sit in ([`DD`] or [`HD`]). This layer knows nothing about
//!   files: a bootblock-only disk, a copy-protected loader's track data, or a
//!   blank image are all perfectly good [`Image`]s. An emulator's floppy
//!   peripheral wants this layer and nothing above it.
//! - **The filesystem layer.** [`Disk`] reads an OFS/FFS volume — `list`,
//!   `read`, `verify`, and [`check`](Disk::check) for every fault at once.
//!   [`Volume`] builds one from nothing, and [`DiskMut`] changes one that
//!   already exists — writing, replacing and deleting files on a working disk.
//!   This is the layer that knows what a file is.
//!
//! An extended ADF, UAE's form of the format with raw tracks in it, is a
//! separate read-only view: [`ExtendedAdf`]. Its raw tracks have no sectors to
//! address, so neither layer above opens one.
//!
//! The layering is one-directional: [`Disk::open`] opens an [`Image`] and then
//! interprets it, and [`Disk::image`] hands the raw view back. Nothing at the
//! raw layer depends on anything above it.
//!
//! Two entry points on the write side. [`Volume`] builds an arbitrary
//! file/directory tree onto a
//! floppy image — DD (880 KB) by default, HD (1.76 MB) via
//! `set_geometry` — `add_file`/`add_dir`, then `build`. [`master`]
//! (and [`master_fs`]) is the common special case: a Kickstart-1.x hunk
//! executable plus a `startup-sequence` that runs it, the disk an Amiga boots
//! straight into. It is the mastering half of an Amiga-assembly build — an
//! assembler emits the hunk executable, this crate writes the bootable disk.
//!
//! Both floppy filesystems are supported ([`FileSystem`]): **OFS** (`DOS\0`,
//! the bare A500/KS1.3 default) and **FFS** (`DOS\1`, denser and faster, but
//! bootable only on KS2.0+). They differ only in their data blocks; the volume
//! structure is identical.
//!
//! **Deterministic** (the determinism contract): every date field is zeroed and
//! block allocation is fixed, so the same exe + names always produce identical
//! bytes — unlike xdftool, which stamps creation dates. That makes the committed
//! `.adf` deliverables byte-reproducible.
//!
//! [`Disk`] is the read side: open an image, `list` directories, `read` files,
//! [`inspect`](Disk::inspect) their on-disk provenance, and `verify` checksums,
//! structure, ownership, data chains, and bitmap agreement — panic-free on
//! malformed input.
//!
//! **General within the floppy shape** — any tree of files and directories,
//! bootable or a plain data disk. It is correct for *any* input: a file of any
//! size chains into extension blocks (not just the 72 that fit a header), names
//! that hash to the same slot chain through the hash table, nested directories
//! to any depth, and a tree too large for the disk is a typed error
//! rather than a corrupt image. International volumes (`DOS\2`/`DOS\3`, as on
//! Workbench 3.0) are read, with their Latin-1 name folding; the writer makes
//! `DOS\0`/`DOS\1`. Names are ISO-8859-1, so `Español` can be written as well
//! as read. Directory-cache and long-name volumes (`DOS\4` to
//! `DOS\7`) are reported as [`Error::UnsupportedFilesystem`]. This crate
//! writes individual floppies. `format198x-commodore-amiga-hdf` writes hard
//! disk images.
//!
//! Layout facts were taken as ground truth from a known-good `xdftool` disk and
//! cross-checked against ADFlib (adflib/ADFlib) and gadf (sphair/gadf, public
//! domain). The block structures used:
//!
//! - **Boot block** (sectors 0–1): the DOS-type byte (`DOS\0` OFS / `DOS\1`
//!   FFS) + the fixed KS1.2+ boot code + `dos.library`, with an add-with-carry
//!   boot checksum. The bootstrap is a constant, volume-independent blob.
//! - **Root block** (block 880 on DD, 1760 on HD — see
//!   [`Geometry::root_block`]): volume name, a 72-slot name-hash table of
//!   top-level entries, the bitmap pointer, dates, and a block checksum.
//! - **Bitmap block** (block 881): one bit per block (1 = free), checksum at
//!   offset 0.
//! - **Directory / file headers**: type `T_HEADER` (2); a directory's 72-slot
//!   table holds child headers hashed by name, a file's holds its data-block
//!   pointers in reverse; secondary type `ST_USERDIR` (2) or `ST_FILE` (−3).
//! - **Data blocks**: OFS wraps each in a 24-byte header (`T_DATA`, header-key,
//!   1-based sequence, data size, next block, checksum) then up to 488 payload
//!   bytes; FFS stores a raw 512-byte sector and relies on the pointer tables.
//!
//! **What a clean [`Image::verify`] does not tell you.** An ADF is decoded
//! sectors with no per-sector check data — that absence is exactly what
//! distinguishes it from a flux-level image such as IPF. So the raw layer can
//! confirm the file is an ADF of a known shape and nothing more; it cannot tell
//! you a sector is intact, because the format does not record enough to know.
//! Soundness is a filesystem question, answered by [`Disk::verify`] and
//! [`Disk::check`].
//!
//! [`Volume`] and [`DiskMut`] use the bounded filesystem writer in
//! `format198x-commodore-amiga-dos`. This crate handles floppy geometry,
//! boot code, reading and verification.

mod check;
mod error;
mod extended;
mod fs;
mod geometry;
mod image;
mod inspect;
mod layout;
mod mutate;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use check::{Problem, Report};
pub use error::Error;
pub use extended::{ExtendedAdf, ExtendedTrack};
pub use fs::FileSystem;
pub use geometry::{DD, DD_82, Geometry, HD};
pub use image::{Image, ImageMut, identify_container};
pub use inspect::{
    ComponentProvenance, FileProvenance, OfsDataProvenance, PathProvenance, VolumeProvenance,
};
pub use mutate::DiskMut;
pub use read::{Disk, Entry, EntryKind};
pub use write::{Volume, master, master_fs};
