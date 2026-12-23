//! Disk images with one deliberate fault each, so the fuzzers start from the
//! readers' error branches. Random mutation rarely builds these: most need a
//! block's checksum put right again after the damage.
//!
//! Every fault names the error its reader must report, and the run fails if it
//! reports another, so a seed cannot quietly stop reaching its branch.

use crate::{Seeds, noise};
use format198x_commodore_amiga_adf as a;

pub fn all(s: &mut Seeds) {
    adf(s);
    adf_addresses(s);
    cbm(s);
}

/// Bytes in an AmigaDOS block.
const BLOCK: usize = 512;
/// The root block of a double-density disk, and the bitmap block after it.
const ROOT: u32 = 880;
const BITMAP: u32 = 881;
/// A block number past the end of the disk.
const OUTSIDE: u32 = 5000;

// Byte offsets of the longwords the faults change. The `FROM_END` fields sit
// at the same distance from the end of a root, header or extension block.
const HEADER_KEY: usize = 4;
const SEQUENCE: usize = 8;
const DATA_SIZE: usize = 12;
const NEXT_DATA: usize = 16;
const CHECKSUM: usize = 20;
const TABLE: usize = 24;
const LAST_POINTER: usize = TABLE + 4 * 71;
const BITMAP_FLAG: usize = BLOCK - 200;
const BITMAP_PAGE: usize = BLOCK - 196;
const FILE_SIZE: usize = BLOCK - 188;
const HASH_CHAIN: usize = BLOCK - 16;
const PARENT: usize = BLOCK - 12;
const EXTENSION: usize = BLOCK - 8;
const SECONDARY: usize = BLOCK - 4;

/// An ADF being damaged.
struct Adf(Vec<u8>);

impl Adf {
    fn get(&self, block: u32, field: usize) -> u32 {
        let at = block as usize * BLOCK + field;
        u32::from_be_bytes(self.0[at..at + 4].try_into().expect("four bytes"))
    }

    /// Store a longword and leave the block's checksum wrong.
    fn put(&mut self, block: u32, field: usize, value: u32) {
        let at = block as usize * BLOCK + field;
        self.0[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    /// Store a longword, then make the block's checksum agree again.
    fn set(&mut self, block: u32, field: usize, value: u32) {
        self.put(block, field, value);
        let checksum = if block == BITMAP { 0 } else { CHECKSUM };
        self.put(block, checksum, 0);
        let sum = (0..BLOCK / 4).fold(0u32, |sum, i| sum.wrapping_add(self.get(block, 4 * i)));
        self.put(block, checksum, sum.wrapping_neg());
    }

    /// The header block of the file or directory at `path`.
    fn header(&self, path: &str) -> u32 {
        a::Disk::open(&self.0)
            .and_then(|disk| disk.inspect(path))
            .expect("path resolves")
            .components
            .last()
            .expect("a component")
            .header_block
    }

    /// Flip the bitmap's bit for `block`.
    fn flip_free(&mut self, block: u32) {
        let bit = block - 2;
        let field = 4 + 4 * (bit / 32) as usize;
        let word = self.get(BITMAP, field) ^ (1 << (bit % 32));
        self.set(BITMAP, field, word);
    }
}

/// A sound volume with a file long enough to need two extension blocks.
fn volume(fs: a::FileSystem) -> Adf {
    let mut v = a::Volume::new("FAULTS", fs);
    v.set_bootable(true);
    v.add_file("big", &noise(80_000, 21)).expect("add");
    v.add_file("small", b"hi\n").expect("add");
    v.add_file("dir/inner", &noise(2000, 22)).expect("add");
    let image = v.build().expect("build");
    a::Disk::open(&image)
        .expect("open")
        .verify()
        .expect("sound before the damage");
    Adf(image)
}

type Damage = fn(&mut Adf);
type Finds = fn(&a::Problem) -> bool;

fn adf(s: &mut Seeds) {
    use a::Problem as P;

    // Name, the damage, what `verify` says, and what `check` must find.
    let either: &[(&str, Damage, &str, Finds)] = &[
        (
            "boot-checksum",
            |d| d.put(0, 100, 0x4E71_4E71),
            "boot checksum",
            |p| matches!(p, P::BootChecksum),
        ),
        (
            "root-checksum",
            |d| d.put(ROOT, CHECKSUM, 1),
            "root checksum",
            |p| matches!(p, P::Checksum { what: "root", .. }),
        ),
        (
            "bitmap-checksum",
            |d| d.put(BITMAP, 0, 1),
            "bitmap checksum",
            |p| matches!(p, P::Checksum { what: "bitmap", .. }),
        ),
        (
            "bitmap-flag",
            |d| d.set(ROOT, BITMAP_FLAG, 0),
            "bitmap references",
            |p| matches!(p, P::BitmapInvalid { .. }),
        ),
        (
            "bitmap-missing",
            |d| d.set(ROOT, BITMAP_PAGE, 0),
            "bitmap references",
            |p| {
                matches!(
                    p,
                    P::InvalidField {
                        field: "bitmap page count",
                        ..
                    }
                )
            },
        ),
        (
            "bitmap-outside",
            |d| d.set(ROOT, BITMAP_PAGE, OUTSIDE),
            "block pointer out of range",
            |p| {
                matches!(
                    p,
                    P::BlockOutOfRange {
                        what: "bitmap page",
                        ..
                    }
                )
            },
        ),
        (
            "bitmap-frees-file",
            |d| d.flip_free(d.header("small")),
            "filesystem structure",
            |p| matches!(p, P::AllocatedButFree { .. }),
        ),
        (
            "bitmap-holds-free",
            |d| d.flip_free(1700),
            "filesystem structure",
            |p| matches!(p, P::UsedButUnreachable { block: 1700 }),
        ),
        (
            "header-checksum",
            |d| d.put(d.header("small"), CHECKSUM, 1),
            "header checksum",
            |p| matches!(p, P::Checksum { what: "header", .. }),
        ),
        (
            "header-key",
            |d| d.set(d.header("small"), HEADER_KEY, 9),
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::InvalidField {
                        field: "header key",
                        ..
                    }
                )
            },
        ),
        (
            "header-parent",
            |d| d.set(d.header("small"), PARENT, 9),
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::InvalidField {
                        field: "parent",
                        ..
                    }
                )
            },
        ),
        (
            "header-secondary",
            |d| d.set(d.header("small"), SECONDARY, 9),
            "unknown secondary type",
            |p| matches!(p, P::UnknownEntry { secondary: 9, .. }),
        ),
        (
            "hash-loop",
            |d| d.set(d.header("small"), HASH_CHAIN, d.header("small")),
            "hash chain loop",
            |p| {
                matches!(
                    p,
                    P::Cycle {
                        what: "hash chain",
                        ..
                    }
                )
            },
        ),
        (
            "hash-outside",
            |d| d.set(d.header("small"), HASH_CHAIN, OUTSIDE),
            "block pointer out of range",
            |p| {
                matches!(
                    p,
                    P::BlockOutOfRange {
                        what: "hash chain",
                        ..
                    }
                )
            },
        ),
        (
            "directory-loop",
            |d| d.set(d.header("dir"), TABLE, d.header("dir")),
            "directory cycle",
            |p| {
                matches!(
                    p,
                    P::Cycle {
                        what: "directory",
                        ..
                    }
                )
            },
        ),
        (
            "extension-checksum",
            |d| d.put(d.get(d.header("big"), EXTENSION), CHECKSUM, 1),
            "extension-block checksum",
            |p| {
                matches!(
                    p,
                    P::Checksum {
                        what: "extension",
                        ..
                    }
                )
            },
        ),
        (
            "extension-loop",
            |d| {
                let first = d.get(d.header("big"), EXTENSION);
                d.set(first, EXTENSION, first);
            },
            "extension chain loop",
            |p| {
                matches!(
                    p,
                    P::Cycle {
                        what: "extension",
                        ..
                    }
                )
            },
        ),
        (
            "extension-outside",
            |d| d.set(d.header("big"), EXTENSION, OUTSIDE),
            "block pointer out of range",
            |p| {
                matches!(
                    p,
                    P::BlockOutOfRange {
                        what: "extension",
                        ..
                    }
                )
            },
        ),
        (
            "extension-count",
            |d| d.set(d.get(d.header("big"), EXTENSION), SEQUENCE, 73),
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::InvalidField {
                        field: "high sequence",
                        ..
                    }
                )
            },
        ),
        (
            "size-huge",
            |d| d.set(d.header("small"), FILE_SIZE, u32::MAX),
            "filesystem structure",
            |p| matches!(p, P::ShortFile { .. }),
        ),
        (
            "data-shared",
            |d| {
                let other = d.get(d.header("dir/inner"), LAST_POINTER);
                d.set(d.header("small"), LAST_POINTER, other);
            },
            "filesystem structure",
            |p| matches!(p, P::DuplicateOwnership { .. }),
        ),
    ];
    // Only OFS data blocks carry headers and checksums, and only an OFS verify
    // follows data pointers itself.
    let ofs_only: &[(&str, Damage, &str, Finds)] = &[
        (
            "data-outside",
            |d| d.set(d.header("small"), LAST_POINTER, OUTSIDE),
            "block pointer out of range",
            |p| matches!(p, P::BlockOutOfRange { what: "data", .. }),
        ),
        (
            "data-checksum",
            |d| d.put(d.get(d.header("small"), LAST_POINTER), CHECKSUM, 1),
            "OFS data-block checksum",
            |p| matches!(p, P::Checksum { what: "data", .. }),
        ),
        (
            "data-oversize",
            |d| d.set(d.get(d.header("small"), LAST_POINTER), DATA_SIZE, 489),
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::InvalidField {
                        field: "data size maximum",
                        ..
                    }
                )
            },
        ),
        (
            "data-loop",
            |d| {
                let block = d.get(d.header("small"), LAST_POINTER);
                d.set(block, NEXT_DATA, block);
            },
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::Cycle {
                        what: "OFS data chain",
                        ..
                    }
                )
            },
        ),
        (
            "data-next-outside",
            |d| {
                d.set(d.get(d.header("small"), LAST_POINTER), NEXT_DATA, OUTSIDE);
            },
            "filesystem structure",
            |p| {
                matches!(
                    p,
                    P::BlockOutOfRange {
                        what: "OFS next_data",
                        ..
                    }
                )
            },
        ),
        (
            "data-chain-differs",
            |d| d.set(d.header("small"), NEXT_DATA, 0),
            "filesystem structure",
            |p| matches!(p, P::DataChainMismatch { .. }),
        ),
        (
            "size-short",
            |d| d.set(d.header("small"), FILE_SIZE, 1),
            "filesystem structure",
            |p| matches!(p, P::LongFile { .. }),
        ),
    ];
    let ffs_only: &[(&str, Damage, &str, Finds)] = &[(
        "data-outside",
        |d| d.set(d.header("small"), LAST_POINTER, OUTSIDE),
        "filesystem structure",
        |p| matches!(p, P::BlockOutOfRange { what: "data", .. }),
    )];

    // OFS reaches every branch FFS does, so FFS gets only its own faults.
    for (fsn, fs, faults) in [
        ("ofs", a::FileSystem::Ofs, [either, ofs_only].concat()),
        ("ffs", a::FileSystem::Ffs, ffs_only.to_vec()),
    ] {
        let sound = volume(fs);
        for (name, damage, says, finds) in faults {
            let mut image = Adf(sound.0.clone());
            damage(&mut image);
            s.target(
                "commodore-amiga-adf",
                |b| {
                    let disk = a::Disk::open(b).expect("a damaged disk still opens");
                    let report = disk.check();
                    let verdict = disk.verify();
                    let expected = verdict == Err(a::Error::Corrupt { what: says })
                        && report.problems.iter().any(finds);
                    if !expected {
                        eprintln!("{fsn}-{name}: verify gave {verdict:?}, check gave:\n{report}");
                    }
                    expected
                },
                vec![(&format!("fault-{fsn}-{name}.adf"), image.0)],
            );
        }
    }
}

/// The ADF target reads a sector address from the image's first four bytes. A
/// volume starts `DOS`, which is always a cylinder too far, so these images
/// have no filesystem and start with an address instead.
fn adf_addresses(s: &mut Seeds) {
    for (name, address, valid) in [
        ("good", [79, 0, 1, 10], true),
        ("bad-cylinder", [80, 0, 1, 10], false),
        ("bad-head", [79, 0, 2, 10], false),
        ("bad-sector", [79, 0, 1, 11], false),
    ] {
        let mut image = a::ImageMut::blank(a::DD);
        image[..4].copy_from_slice(&address);
        s.target(
            "commodore-amiga-adf",
            |b| {
                let image = a::Image::open(b).expect("open");
                let cylinder = u16::from_le_bytes([b[0], b[1]]);
                image.sector(cylinder, b[2], b[3]).is_ok() == valid
            },
            vec![(&format!("address-{name}.adf"), image)],
        );
    }
}

/// The three Commodore disk readers share a layout and an error enum shape, so
/// each fault is written once. `$dir` is the first directory sector.
fn cbm(s: &mut Seeds) {
    use format198x_commodore_c64_d64 as d64;
    use format198x_commodore_c64_d81 as d81;
    use format198x_commodore_c128_d71 as d71;

    macro_rules! faults {
        ($m:ident, $prog:ident, $error:ident, $dir:expr, $target:literal, $ext:literal) => {{
            use $m::$error as E;
            // Three blocks of data, so the chain has a first, middle and last.
            let sound = $m::master(
                "FAULTS",
                "FT",
                &[$m::$prog {
                    name: "CHAIN".to_owned(),
                    data: noise(700, 23),
                    blocks: 0,
                }],
            )
            .expect("master");
            let entry = &$m::parse_directory(&sound).expect("directory").entries[0];
            let first = (entry.start_track, entry.start_sector);
            let link = |(track, sector): (u8, u8)| {
                let block = $m::read_sector(&sound, track, sector).expect("read");
                (block[0], block[1])
            };
            let middle = link(first);
            let last = link(middle);
            assert_eq!(link(last).0, 0, "the third block ends the file");

            // Change two bytes of one sector: a chain link, or an entry's start.
            let patch = |(track, sector): (u8, u8), at: usize, bytes: (u8, u8)| {
                let mut image = sound.clone();
                let mut block = [0u8; 256];
                block.copy_from_slice($m::read_sector(&image, track, sector).expect("read"));
                block[at] = bytes.0;
                block[at + 1] = bytes.1;
                $m::write_sector(&mut image, track, sector, &block).expect("write");
                image
            };
            let dir: (u8, u8) = $dir;
            let items = vec![
                (
                    concat!("fault-file-loop", $ext),
                    patch(last, 0, first),
                    E::CyclicFileChain {
                        track: first.0,
                        sector: first.1,
                    },
                ),
                (
                    concat!("fault-file-self-loop", $ext),
                    patch(middle, 0, middle),
                    E::CyclicFileChain {
                        track: middle.0,
                        sector: middle.1,
                    },
                ),
                (
                    concat!("fault-file-bad-track", $ext),
                    patch(middle, 0, (99, 0)),
                    E::InvalidTrack { track: 99 },
                ),
                (
                    concat!("fault-file-bad-sector", $ext),
                    patch(middle, 0, (1, 200)),
                    E::InvalidSector {
                        track: 1,
                        sector: 200,
                    },
                ),
                (
                    concat!("fault-file-empty-end", $ext),
                    patch(last, 0, (0, 0)),
                    E::InvalidLastSectorByteCount {
                        track: last.0,
                        sector: last.1,
                        count: 0,
                    },
                ),
                (
                    concat!("fault-start-bad-track", $ext),
                    patch(dir, 3, (99, 0)),
                    E::InvalidTrack { track: 99 },
                ),
                (
                    concat!("fault-start-bad-sector", $ext),
                    patch(dir, 3, (1, 200)),
                    E::InvalidSector {
                        track: 1,
                        sector: 200,
                    },
                ),
                (
                    concat!("fault-directory-loop", $ext),
                    patch(dir, 0, dir),
                    E::CyclicDirectoryChain {
                        track: dir.0,
                        sector: dir.1,
                    },
                ),
                (
                    concat!("fault-directory-bad-track", $ext),
                    patch(dir, 0, (99, 0)),
                    E::InvalidTrack { track: 99 },
                ),
                (
                    concat!("fault-directory-bad-sector", $ext),
                    patch(dir, 0, (1, 200)),
                    E::InvalidSector {
                        track: 1,
                        sector: 200,
                    },
                ),
                (
                    // A closed SEQ file, starting where the PRG did.
                    concat!("fault-no-program", $ext),
                    patch(dir, 2, (0x81, first.0)),
                    E::NoLoadableEntries,
                ),
            ];
            for (name, image, error) in items {
                s.target(
                    $target,
                    |b| {
                        let found = $m::extract_first_prg(b);
                        let expected = found.as_ref().err() == Some(&error);
                        if !expected {
                            eprintln!("{name}: expected {error:?}, got {found:?}");
                        }
                        expected
                    },
                    vec![(name, image)],
                );
            }
        }};
    }
    faults!(
        d64,
        D64Program,
        D64ParseError,
        (18, 1),
        "commodore-c64-d64",
        ".d64"
    );
    faults!(
        d71,
        D71Program,
        D71ParseError,
        (18, 1),
        "commodore-c128-d71",
        ".d71"
    );
    faults!(
        d81,
        D81Program,
        D81ParseError,
        (40, 3),
        "commodore-c64-d81",
        ".d81"
    );
}
