# format198x-acorn-dfs

Reads and writes the discs a BBC Micro's Acorn DFS uses, as `.ssd` and `.dsd`
images. No dependencies.

Each side of a disc has its own catalogue: a title, what SHIFT and BREAK should
do, and up to 31 files.

```rust
use format198x_acorn_dfs::{Boot, EIGHTY_TRACKS, File, Side};

let mut side = Side::new(EIGHTY_TRACKS);
side.title = b"MY GAME".to_vec();
side.boot = Boot::Run; // SHIFT and BREAK do *RUN !BOOT
side.files.push(File {
    directory: b'$',
    name: b"!BOOT".to_vec(),
    load_address: 0xffff_1900,
    execution_address: 0xffff_1900,
    locked: false,
    data: vec![0x60],
});
let ssd = side.write()?;
assert_eq!(ssd.len(), 204_800);
assert_eq!(Side::read(&ssd)?, side);
# Ok::<(), format198x_acorn_dfs::Error>(())
```

An `.ssd` image is one side. A `.dsd` image holds two, a track from each in
turn: `split_sides` and `join_sides` convert between them.

Many images are cut short after the last file, and those are read too. Files
are written one after another from sector 2, so writing a disc back packs it.

A side reads only if every file is all there.
Watford Electronics' 62-file discs read as their first 31 files. Acorn's later
ADFS has [its own crate](https://crates.io/crates/format198x-acorn-adfs).
