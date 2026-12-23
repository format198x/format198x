use crate::error::Error;

/// Bytes per disk block (sector).
pub const BSIZE: usize = 512;
/// Hash-table / data-pointer slots per header block.
pub const HT_SIZE: usize = 72;
/// Payload bytes per OFS data block (512 − the 24-byte OFS data header).
pub const OFS_DATA: usize = BSIZE - 24;

/// Primary block type for headers.
pub const T_HEADER: u32 = 2;
/// Primary block type for OFS data blocks.
pub const T_DATA: u32 = 8;
/// Primary block type for file-extension lists (data pointers beyond a header's
/// 72 slots).
pub const T_LIST: u32 = 16;
/// Secondary type: root.
pub const ST_ROOT: u32 = 1;
/// Secondary type: user directory.
pub const ST_USERDIR: u32 = 2;
/// Secondary type: file (−3 as a two's-complement u32).
pub const ST_FILE: u32 = (-3i32) as u32;

/// AmigaDOS name length limit.
pub const MAX_NAME: usize = 30;

/// Protection bits for the executable. The low nibble is the RWED set, stored
/// **active-low** — a set bit *revokes* that permission — so `0x00` grants read,
/// write, execute, and delete: a normal, runnable file. The executable must be
/// readable and executable, because the CLI `LoadSeg`s the command named in
/// `startup-sequence`; revoking read breaks that on any Kickstart that enforces
/// protection.
///
/// An earlier `0x0d` (read/write/delete revoked) was copied from an xdftool
/// disk and *looked* fine because KS1.3 ignores protection on LoadSeg — but it
/// fails on KS2.0+ with "file is read protected". See the demand-gate-adf-master
/// decision log (2026-07-10). Fixing it also makes the OFS disks portable to
/// KS2.0+, not just KS1.3.
pub const EXE_PROTECT: u32 = 0x00;

pub fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_be_bytes());
}

pub fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// The 512-byte slice for block `n` within the disk image.
pub fn block_mut(img: &mut [u8], n: u32) -> &mut [u8] {
    let off = n as usize * BSIZE;
    &mut img[off..off + BSIZE]
}

/// The AmigaDOS block checksum: the value that makes the sum of all 128
/// longwords come to zero, with the checksum field (`chk_off`) taken as zero.
/// Headers and data blocks put it at offset 20; the bitmap block at offset 0.
pub fn checksum(block: &[u8], chk_off: usize) -> u32 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i < BSIZE {
        if i != chk_off {
            sum = sum.wrapping_add(read_u32(block, i));
        }
        i += 4;
    }
    sum.wrapping_neg()
}

/// AmigaDOS filename hash → slot in a 72-entry table. `h = len; for each byte
/// h = (h*13 + toupper(c)) & 0x7ff; slot = h % 72`.
///
/// The bytes are the name's ISO-8859-1 bytes, which are its `char` values, not its UTF-8 encoding, folded
/// by [`fold`]. A `char` above U+00FF cannot be on disk; it hashes to some
/// slot, and [`name_eq`] then matches nothing there.
pub fn name_hash(name: &str, intl: bool) -> usize {
    let mut h = name.chars().count() as u32;
    for c in name.chars() {
        h = h.wrapping_mul(13).wrapping_add(fold(c, intl) as u32) & 0x7ff;
    }
    (h as usize) % HT_SIZE
}

/// AmigaDOS's `toupper` for names. Every volume folds `a`–`z`. International
/// volumes (`DOS\2` and `DOS\3`) also fold the Latin-1 lower-case letters
/// `0xE0`–`0xFE`, except `0xF7` (÷), to the capitals `0x20` below them, as
/// amitools does for an international volume.
pub fn fold(c: char, intl: bool) -> char {
    let c = c.to_ascii_uppercase();
    match c as u32 {
        code @ 0xE0..=0xFE if intl && code != 0xF7 => char::from((code - 0x20) as u8),
        _ => c,
    }
}

/// AmigaDOS pathname equality under [`fold`]. Compares `char`s, so Latin-1
/// names read from disk match exactly; locale and Unicode folding are not part
/// of the on-disk contract.
pub fn name_eq(left: &str, right: &str, intl: bool) -> bool {
    left.chars()
        .map(|c| fold(c, intl))
        .eq(right.chars().map(|c| fold(c, intl)))
}

/// Write a `name_len`-prefixed AmigaDOS name into `block` ending at its tail
/// (the name field ends 80 bytes from the block end: len byte at `BSIZE-80`).
/// The name must have passed [`validate_name`].
pub fn put_name(block: &mut [u8], name: &str) {
    let name = latin1(name);
    block[BSIZE - 80] = name.len() as u8;
    block[BSIZE - 79..BSIZE - 79 + name.len()].copy_from_slice(&name);
}

/// A name as AmigaDOS stores it: ISO-8859-1, one byte for each character. The
/// name must have passed [`validate_name`], so every character fits a byte.
pub fn latin1(name: &str) -> Vec<u8> {
    name.chars().map(|c| c as u8).collect()
}

/// Accept 1 to 30 characters, each of which ISO-8859-1 can hold.
pub fn validate_name(name: &str, what: &'static str) -> Result<(), Error> {
    let len = name.chars().count();
    if !(1..=MAX_NAME).contains(&len) || name.chars().any(|c| c > '\u{FF}') {
        return Err(Error::InvalidName { what, len });
    }
    Ok(())
}

/// The immutable 512-byte slice for block `n`.
pub fn block(img: &[u8], n: u32) -> &[u8] {
    let off = n as usize * BSIZE;
    &img[off..off + BSIZE]
}
