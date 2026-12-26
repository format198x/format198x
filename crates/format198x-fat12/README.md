# format198x-fat12

Reads and writes FAT12 floppy disk images: the layout MS-DOS, MSX and Atari ST
disks share, usually kept as `.dsk`, `.st` or `.img`. No dependencies.

```rust
use format198x_fat12::{Disk, File, Layout};

let mut disk = Disk::new(Layout::SINGLE_SIDED_360K);
disk.files.push(File::new("README.TXT", b"Hello".to_vec())?);
let image = disk.write()?;
assert_eq!(image.len(), 360 * 1024);
assert_eq!(Disk::read(&image)?, disk);
# Ok::<(), format198x_fat12::Error>(())
```

`Layout` has constants for the eight floppy formats from 160 to 720 KB, and can
describe others with 512-byte sectors. Reading takes the layout from the boot
sector. If that doesn't describe one, as on the earliest disks, it goes by the
first byte of the file table.

- **The boot sector's code is yours to supply.** It belongs to the machine, so
  `Disk::boot` starts blank. Writing fills in only the bytes that describe the
  layout.
- **Only the root directory is read.** Folders are named, and a disk with any
  can't be written back. Long file names are ignored, leaving the short ones.
- **Files are written in one piece, in order**, so writing a disk back packs it
  and drops anything outside the files.
- **A disk reads only if every file is all there.** Images may stop after the
  last file.
