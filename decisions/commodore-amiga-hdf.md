# Whole-drive Amiga HDF with one FFS data partition

Format198x writes the whole-drive RDB and classic FFS layout for Build198x.
The ADF and HDF crates share the AmigaDOS block writer through a volume slice.
Each container owns its own geometry and boot rules.

The flat image is exactly 2 MiB, with 128 cylinders, one head, 32 sectors per
track and 512 bytes per sector. Cylinder 0 is reserved for RDB metadata. The
`RDSK` at sector 0 points to the single `PART` at sector 1. Both records
store 64 big-endian longwords with a wrapping checksum sum of zero. The
`DH1` partition occupies cylinders 1 through 127 (4,064 blocks), automounts,
and has booting disabled. Its type is classic FFS (`DOS\1`).

The partition has two reserved blocks. Its root and single bitmap are at
partition-relative blocks 2,032 and 2,033. The bitmap describes only blocks
inside the partition and keeps both metadata blocks occupied. The filesystem
writer sees only the partition slice. Fixed geometry puts a bound on allocation
and leaves the RDB untouched when the filesystem fills. The tree is laid out
in insertion order with zero datestamps.

Period authority comes from Commodore's Amiga Native Developer Kit
[`devices/hardblocks.i`](https://d0.se/include/devices/hardblocks.i)
(`RigidDiskBlock` and `PartitionBlock`) and
[`dos/filehandler.h`](https://d0.se/include/dos/filehandler.h) (`DosEnvec`).
The [ADF decision](commodore-amiga-adf.md) records the shared OFS/FFS layout.
Raw partition images, configurable geometry, multiple partitions, bootable
hard disks and other DOS types are outside this profile.

## Reproduce the reference check

Install [amitools](https://amitools.readthedocs.io/en/latest/tools/rdbtool.html)
0.10.2 with `pipx install 'amitools==0.10.2'`. With its commands on `PATH`, run
`python3 scripts/check-reference.py --strict --check hdf-write`. The check
opens and exports `DH1` with `rdbtool`, then lists and recovers the files with
`xdftool` and compares their bytes. The independent tools confirmed the
geometry, `DOS\1` type, automount and disabled boot flags. The Rust tests
check the exact RDB and partition checksums and the allocation boundary.

Generate the same original fixture and its expected files with
`cargo run -p format198x-commodore-amiga-hdf --example amiga-hdf-fixture -- OUTPUT_DIRECTORY`.
The 40,001-byte payload uses a file extension block. The text file is two
directories deep. The fixture also includes an empty directory.

## Guest readback

FS-UAE 3.2.35 ran an Amiga 1200 (PAL) with Kickstart 3.1 rev 40.68 (A1200)
and Workbench 3.1 rev 40.42 booted from DF0. The HDF was the secondary,
read-only data drive on the emulated A1200 internal IDE controller. Kickstart
supplied the FFS handler. The RDB has no filesystem header or embedded handler,
and the startup script only copies files.

Set these options using a licensed ROM and a disposable copy of the licensed
Workbench boot disk. `Evidence` is a writable host directory mapped through
UAE's directory filesystem. See the
[FS-UAE hard drive guide](https://fs-uae.net/docs/3/hard-drives/).

```ini
amiga_model = A1200
kickstart_file = /absolute/path/to/kickstart.rom
floppy_drive_0 = /absolute/path/to/workbench-copy.adf
hard_drive_0 = /absolute/path/to/guest-output
hard_drive_0_label = Evidence
hard_drive_1 = /absolute/path/to/qualify.hdf
hard_drive_1_type = rdb
hard_drive_1_controller = ide0
hard_drive_1_read_only = 1
```

Run these commands in the guest Shell, or use them as the startup sequence
on the disposable copy.

```text
C:Copy QUALIFY:docs/nested/hello.txt Evidence:hello.txt
C:Copy QUALIFY:docs/payload.bin Evidence:payload.bin
```

Both guest copies matched the generator's expected bytes. These SHA-256
digests identify the input image and the two recovered files.

| File | SHA-256 |
| --- | --- |
| `qualify.hdf` | `a319dfca1f42b0ad8a0bb551ee8f41f68e370171fde11b7cc2f8ea0a7dadd9f5` |
| `hello.txt` | `e7bf8c14df160ab82b133e439573e15b956b363d5931886804014d3dfa8c9b19` |
| `payload.bin` | `24a5ebf4813bd40067aaa5ad2ea5ccdc005dab3b00f47d6640672d7b82aa4bb8` |
