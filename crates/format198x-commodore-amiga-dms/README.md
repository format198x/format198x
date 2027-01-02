# format198x-commodore-amiga-dms

Unpacks Amiga **DMS** archives into disk images, in Rust. No dependencies.

Disk Masher, by SDS Software, packed a whole floppy disk into one file. Most
Amiga demos and disk magazines were passed round as `.dms` files, and Aminet
still holds hundreds of them.

```rust,no_run
use format198x_commodore_amiga_dms::Archive;

let archive = Archive::read(&std::fs::read("Demo.dms")?)?;
std::fs::write("Demo.adf", &archive.disk)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

- **Every compression mode unpacks:** none, Simple, Quick, Medium, Deep, Heavy 1
  and Heavy 2. Every checksum is verified.
- **The disk is always whole.** A large disk was often sent as two archives of
  half the tracks each. The tracks an archive doesn't hold are zeros, and
  `missing` lists them.
- **High density disks** unpack to 1,802,240 bytes.
- **Encrypted archives** need `read_with_password`.
- **The banner and `FILE_ID.DIZ` text** come separately. Boot blocks that
  bulletin boards added to advertise themselves are left out, as DMS did.
- **A damaged archive gives an error**, not part of a disk. Memory use stays
  within a few megabytes whatever the file says.

It doesn't make archives, and it doesn't read FMS archives, which hold files
instead of a disk.

## Sources

DMS had no published specification. This crate follows **xDMS 1.3** (1999), by
Andre Rodrigues de la Rocha, who released it "as public domain software. You can
spread it, modify it and use it in any way you like." The code was written for
this crate from those algorithms. The names of the modes, and what DMS did with a
disk, come from SDS Software's own *DMS.doc* for version 1.03 (1991).

On every change, xDMS and this crate unpack the same archives and must agree.

## Licence

GPL-2.0-or-later.
