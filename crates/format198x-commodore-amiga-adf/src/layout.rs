use crate::fs::FileSystem;
#[cfg(test)]
pub(crate) use format198x_commodore_amiga_dos::layout::fold;
pub(crate) use format198x_commodore_amiga_dos::layout::{
    BSIZE, EXE_PROTECT, HT_SIZE, MAX_NAME, OFS_DATA, ST_FILE, ST_ROOT, ST_USERDIR, T_DATA,
    T_HEADER, T_LIST, block, block_mut, checksum, latin1, name_eq, name_hash, put_u32, read_u32,
};

pub(crate) fn validate_name(name: &str, what: &'static str) -> Result<(), crate::Error> {
    Ok(format198x_commodore_amiga_dos::layout::validate_name(
        name, what,
    )?)
}

/// The standard KS1.2+ OFS boot block: `DOS\0`, its checksum, the boot code,
/// and `dos.library`. 49 nonzero bytes; the rest of the 1024-byte boot area is
/// zero. Volume-independent — verified to boot on A500/KS1.3.
///
/// From offset 8 these are Commodore `Install`'s KS1.2/1.3 template, byte for
/// byte. That includes the root-block pointer at offset 8, which is 880 even
/// on HD disks, whose root is at 1760: Install writes the template unchanged
/// whatever the disk's size, and the system does not read the field.
pub(crate) const BOOT_PREFIX: [u8; 49] = [
    0x44, 0x4f, 0x53, 0x00, 0xc0, 0x20, 0x0f, 0x19, 0x00, 0x00, 0x03, 0x70, 0x43, 0xfa, 0x00, 0x18,
    0x4e, 0xae, 0xff, 0xa0, 0x4a, 0x80, 0x67, 0x0a, 0x20, 0x40, 0x20, 0x68, 0x00, 0x16, 0x70, 0x00,
    0x4e, 0x75, 0x70, 0xff, 0x60, 0xfa, 0x64, 0x6f, 0x73, 0x2e, 0x6c, 0x69, 0x62, 0x72, 0x61, 0x72,
    0x79,
];

/// The boot-block checksum over the 1024-byte boot area: add every longword
/// with end-around carry, then complement. Distinct from [`checksum()`] — the
/// bootstrap ROM verifies the boot block with this add-with-carry variant.
/// The caller zeroes the checksum field (offset 4) before calling.
pub(crate) fn boot_checksum(boot: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i < 1024 {
        let (s, carried) = sum.overflowing_add(read_u32(boot, i));
        sum = if carried { s.wrapping_add(1) } else { s };
        i += 4;
    }
    !sum
}

/// Write the boot block (sectors 0–1): the DOS-type marker, the filesystem's
/// type byte, and a freshly computed boot checksum. A `bootable` disk also
/// carries the fixed bootstrap blob (reproduced byte-for-byte for OFS); a data
/// disk gets only `DOS` + type + checksum — mountable, but the ROM finds no
/// bootstrap to run.
pub(crate) fn write_boot_block(img: &mut [u8], fs: FileSystem, bootable: bool) {
    if bootable {
        img[..BOOT_PREFIX.len()].copy_from_slice(&BOOT_PREFIX);
    } else {
        img[0..4].copy_from_slice(b"DOS\0");
    }
    img[3] = fs.dos_type();
    put_u32(img, 4, 0); // zero the checksum field before computing
    let c = boot_checksum(&img[..1024]);
    put_u32(img, 4, c);
}

/// Whether the boot area carries a bootstrap to run.
///
/// The ROM reads both boot sectors — 1024 bytes — and checksums all of them,
/// but it *executes* from offset 12, which is in the first. So a bootstrap
/// begins in sector 0, and this looks only there. Bytes in sector 1 with
/// sector 0 empty are not a bootstrap: nothing would ever jump to them.
///
/// Real disks do carry such bytes. A formatted-but-not-installed disk whose
/// second boot sector holds leftover filler is a data disk with litter in a
/// reserved block, not a disk with a broken bootstrap, and calling it corrupt
/// would send a reader looking for a fault that is not there.
///
/// The first twelve bytes are header fields — DOS type, boot checksum, and the
/// root-block pointer — so the bootstrap, if there is one, starts at offset 12.
/// (AmigaDOS Manual / RKM: "Execution starts at location 12 of the sectors that
/// were read in.")
pub(crate) fn has_boot_code(img: &[u8]) -> bool {
    img[12..BSIZE].iter().any(|&b| b != 0)
}

/// Whether the whole boot area is the filler that Kickstart 1.x `Format` wrote
/// to every sector: each longword `DOS` followed by one byte, usually counting
/// `DOS\0`, `DOS\1`, … through each pair of sectors.
///
/// Commodore's own Workbench 1.2 and 1.3 Extras disks carry it, because they
/// were formatted and never had `Install` run; the same pattern fills their
/// unused data blocks. It is not a bootstrap: 68000 code cannot be made only
/// of `DOS` longwords, and the ROM, finding its checksum wrong, does not boot
/// the disk.
pub(crate) fn is_format_filler(img: &[u8]) -> bool {
    let (words, _) = img[..2 * BSIZE].as_chunks::<4>();
    words.iter().all(|word| &word[..3] == b"DOS")
}
