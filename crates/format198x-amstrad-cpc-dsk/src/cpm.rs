//! What the +3DOS and AMSDOS writers share: CP/M directory entries and
//! allocation on a 40-track, single-sided disk, and the DSK around it.

use std::collections::BTreeSet;

/// Bytes on a track: nine 512-byte sectors.
pub const TRACK_LENGTH: usize = 9 * 512;
/// Tracks on the disk.
pub const TRACKS: u8 = 40;
const BLOCK_LENGTH: usize = 1024;
const RECORD_LENGTH: usize = 128;
const ENTRY_LENGTH: usize = 32;
const ENTRIES: usize = 64;
/// Blocks the directory fills, before the first file's.
const DIRECTORY_BLOCKS: usize = 2;

/// A name as the directory holds it: eight characters and three, padded with
/// spaces. `allowed` says which characters besides `A-Z` and `0-9` it may use.
pub fn filename(name: &str, allowed: &[u8]) -> Result<[u8; 11], String> {
    let (stem, extension) = name.split_once('.').unwrap_or((name, ""));
    let valid = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || allowed.contains(&b))
    };
    if stem.is_empty()
        || stem.len() > 8
        || extension.len() > 3
        || !valid(stem)
        || !valid(extension)
        || (name.contains('.') && extension.is_empty())
    {
        return Err(format!("invalid uppercase 8.3 filename: {name}"));
    }
    let mut result = [b' '; 11];
    result[..stem.len()].copy_from_slice(stem.as_bytes());
    result[8..8 + extension.len()].copy_from_slice(extension.as_bytes());
    Ok(result)
}

/// Write files, in order and under user 0, to a volume that starts with its
/// directory. `full` is the error when the disk or the directory runs out.
pub fn write_files(
    volume: &mut [u8],
    files: &[([u8; 11], &[u8])],
    full: &str,
) -> Result<(), String> {
    let blocks_available = volume.len() / BLOCK_LENGTH;
    let mut names = BTreeSet::new();
    let (mut block, mut entry) = (DIRECTORY_BLOCKS, 0usize);
    for (name, contents) in files {
        if !names.insert(name) {
            return Err(format!("duplicate filename: {}", shown(name)));
        }
        if contents.is_empty() {
            return Err(format!("empty file: {}", shown(name)));
        }
        for (extent, bytes) in contents.chunks(16 * BLOCK_LENGTH).enumerate() {
            let blocks = bytes.len().div_ceil(BLOCK_LENGTH);
            if entry >= ENTRIES || block + blocks > blocks_available {
                return Err(full.into());
            }
            let slot = &mut volume[entry * ENTRY_LENGTH..][..ENTRY_LENGTH];
            slot.fill(0);
            slot[1..12].copy_from_slice(name);
            slot[12] = u8::try_from(extent).map_err(|_| "extent overflow")?;
            slot[15] =
                u8::try_from(bytes.len().div_ceil(RECORD_LENGTH)).map_err(|_| "record overflow")?;
            for (index, pointer) in slot[16..16 + blocks].iter_mut().enumerate() {
                *pointer = u8::try_from(block + index).map_err(|_| "block overflow")?;
            }
            volume[block * BLOCK_LENGTH..][..bytes.len()].copy_from_slice(bytes);
            block += blocks;
            entry += 1;
        }
    }
    Ok(())
}

fn shown(name: &[u8; 11]) -> String {
    let text = String::from_utf8_lossy(name);
    let (stem, extension) = (text[..8].trim_end(), text[8..].trim_end());
    if extension.is_empty() {
        stem.to_owned()
    } else {
        format!("{stem}.{extension}")
    }
}

/// A standard DSK of `disk`, whose sectors are numbered from `first_id`.
/// `order` is the order they pass the head in, counted from 0, and `gap` the
/// formatting gap between them.
pub fn image(disk: &[u8], first_id: u8, order: [u8; 9], gap: u8) -> Vec<u8> {
    let track_size = 256 + TRACK_LENGTH;
    let mut image = vec![0; 256 + usize::from(TRACKS) * track_size];
    image[..34].copy_from_slice(b"MV - CPCEMU Disk-File\r\nDisk-Info\r\n");
    image[0x30] = TRACKS;
    image[0x31] = 1;
    image[0x32..0x34].copy_from_slice(&0x1300u16.to_le_bytes());
    for (track, sectors) in (0..TRACKS).zip(disk.as_chunks::<TRACK_LENGTH>().0) {
        let start = 256 + usize::from(track) * track_size;
        image[start..start + 12].copy_from_slice(b"Track-Info\r\n");
        image[start + 0x10] = track;
        image[start + 0x14..start + 0x18].copy_from_slice(&[2, 9, gap, 0xe5]);
        for (position, sector) in order.into_iter().enumerate() {
            let header = start + 0x18 + position * 8;
            image[header..header + 4].copy_from_slice(&[track, 0, first_id + sector, 2]);
            let data = start + 256 + position * 512;
            image[data..data + 512].copy_from_slice(&sectors[usize::from(sector) * 512..][..512]);
        }
    }
    image
}
