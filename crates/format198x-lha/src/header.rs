//! Member headers, levels 0 to 2.

use crate::{Error, Member, Method, Modified, crc};
use alloc::vec::Vec;

/// Bytes every level shares, up to and including the level itself.
const COMMON: usize = 21;

fn u16_at(data: &[u8], at: usize) -> Result<u16, Error> {
    let bytes = data.get(at..at + 2).ok_or(Error::Truncated)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], at: usize) -> Result<u32, Error> {
    Ok(u32::from(u16_at(data, at)?) | u32::from(u16_at(data, at + 2)?) << 16)
}

fn u64_at(data: &[u8], at: usize) -> Result<u64, Error> {
    Ok(u64::from(u32_at(data, at)?) | u64::from(u32_at(data, at + 4)?) << 32)
}

/// Whether `data` starts with what looks like a member header.
pub fn looks_like(data: &[u8]) -> bool {
    data.get(..COMMON).is_some_and(|h| {
        h[2] == b'-' && h[3] == b'l' && h[6] == b'-' && h[20] <= 3 && (h[0] != 0 || h[20] >= 2)
    })
}

/// Read the member at the start of `data`, and the length of it all.
pub fn read(data: &[u8]) -> Result<(Member<'_>, usize), Error> {
    if data.len() < COMMON {
        return Err(Error::Truncated);
    }
    if data[2] != b'-' || data[6] != b'-' {
        return Err(Error::NotLha);
    }
    let level = data[20];
    let mut member = Member {
        method: Method::from_id([data[2], data[3], data[4], data[5], data[6]]),
        level,
        path: Vec::new(),
        size: u64::from(u32_at(data, 11)?),
        modified: match u32_at(data, 15)? {
            0 => None,
            seconds if level == 2 => Some(Modified::Unix(seconds)),
            packed => Some(Modified::Dos {
                time: packed as u16,
                date: (packed >> 16) as u16,
            }),
        },
        crc: None,
        os: None,
        comment: None,
        packed: &[],
    };
    let packed_size = u64::from(u32_at(data, 7)?);
    let (header, packed_size) = match level {
        0 | 1 => read_short(data, &mut member, packed_size)?,
        2 => read_long(data, &mut member, packed_size)?,
        _ => return Err(Error::UnsupportedLevel(level)),
    };
    let end = usize::try_from(packed_size)
        .ok()
        .and_then(|size| header.checked_add(size))
        .ok_or(Error::Truncated)?;
    member.packed = data.get(header..end).ok_or(Error::Truncated)?;
    Ok((member, end))
}

/// Levels 0 and 1: a one-byte size and checksum, and the name in the header.
fn read_short(
    data: &[u8],
    member: &mut Member<'_>,
    mut packed_size: u64,
) -> Result<(usize, u64), Error> {
    let mut end = usize::from(data[0]) + 2;
    let header = data.get(..end).ok_or(Error::Truncated)?;
    let sum = header[2..].iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
    if sum != data[1] {
        return Err(Error::BadHeaderChecksum);
    }
    let name_end = COMMON + 1 + usize::from(*header.get(COMMON).ok_or(Error::BadHeader)?);
    let name = header.get(COMMON + 1..name_end).ok_or(Error::BadHeader)?;
    let (name, note) = split_note(name);
    let mut names = Names {
        name: name.to_vec(),
        folder: Vec::new(),
    };
    member.comment = note.map(<[u8]>::to_vec);
    let rest = &header[name_end..];
    if member.level == 0 {
        // The oldest archives stop after the name, with no CRC.
        if !rest.is_empty() {
            member.crc = Some(u16_at(rest, 0).map_err(|_| Error::BadHeader)?);
            member.os = rest.get(2).copied();
        }
    } else {
        if rest.len() < 5 {
            return Err(Error::BadHeader);
        }
        member.crc = Some(u16_at(rest, 0)?);
        member.os = Some(rest[2]);
        // Extended headers follow, and count as part of the packed size.
        let first = usize::from(u16_at(header, end - 2)?);
        let extended = read_extended(data, end, first, None, member, &mut names)?;
        packed_size = match extended.packed_size {
            Some(size) => size,
            None => packed_size
                .checked_sub((extended.end - end) as u64)
                .ok_or(Error::BadHeader)?,
        };
        end = extended.end;
    }
    member.path = names.join();
    Ok((end, packed_size))
}

/// Level 2: a two-byte size covering every extended header.
fn read_long(
    data: &[u8],
    member: &mut Member<'_>,
    packed_size: u64,
) -> Result<(usize, u64), Error> {
    let mut end = usize::from(u16_at(data, 0)?);
    if end < 26 {
        return Err(Error::BadHeader);
    }
    if data.get(23) == Some(&b'K') {
        // LHA for OS-9/68K leaves the size field out of its own count.
        end += 2;
    }
    let header = data.get(..end).ok_or(Error::Truncated)?;
    member.crc = Some(u16_at(header, 21)?);
    member.os = Some(header[23]);
    let mut names = Names::default();
    let first = usize::from(u16_at(header, 24)?);
    let extended = read_extended(header, 26, first, Some(end), member, &mut names)?;
    member.path = names.join();
    Ok((end, extended.packed_size.unwrap_or(packed_size)))
}

struct Extended {
    /// Where the chain ends.
    end: usize,
    /// The packed size, if a 64-bit one was given.
    packed_size: Option<u64>,
}

/// Walk the chain of extended headers from `at`. `whole` is the length of a
/// header that contains them all.
/// Each one's last two bytes give the size of the next, and zero ends them.
fn read_extended(
    data: &[u8],
    mut at: usize,
    mut size: usize,
    whole: Option<usize>,
    member: &mut Member<'_>,
    names: &mut Names,
) -> Result<Extended, Error> {
    let mut header_crc = None;
    let mut packed_size = None;
    while size != 0 {
        if size < 3 || whole.is_some_and(|end| size > end - at) {
            return Err(Error::BadHeader);
        }
        let body = data.get(at..at + size).ok_or(Error::Truncated)?;
        let field = &body[1..size - 2];
        match body[0] {
            0x00 if field.len() >= 2 => header_crc = Some((at + 1, u16_at(field, 0)?)),
            0x01 => {
                let (name, note) = split_note(field);
                names.name = name.to_vec();
                if let Some(note) = note {
                    member.comment = Some(note.to_vec());
                }
            }
            0x02 => names.folder = field.to_vec(),
            // Sizes of 4 GB and over, packed and unpacked.
            0x42 if field.len() >= 16 => {
                packed_size = Some(u64_at(field, 0)?);
                member.size = u64_at(field, 8)?;
            }
            // 71 is the comment LhA for the Amiga writes.
            0x3F | 0x71 => member.comment = Some(field.to_vec()),
            0x54 if field.len() >= 4 => {
                member.modified = Some(Modified::Unix(u32_at(field, 0)?));
            }
            _ => {}
        }
        at += size;
        size = usize::from(u16_at(body, size - 2)?);
    }
    // The CRC covers the whole header, with its own two bytes as zeros.
    if let Some((field, stated)) = header_crc {
        let end = whole.unwrap_or(at);
        let found = crc::update(0, &data[..field]);
        let found = crc::update(found, &[0, 0]);
        if crc::update(found, &data[field + 2..end]) != stated {
            return Err(Error::BadHeaderChecksum);
        }
    }
    Ok(Extended {
        end: at,
        packed_size,
    })
}

/// LhA for the Amiga keeps a file's comment after its name and a zero byte.
fn split_note(name: &[u8]) -> (&[u8], Option<&[u8]>) {
    match name.iter().position(|&b| b == 0) {
        Some(at) => (
            &name[..at],
            Some(&name[at + 1..]).filter(|note| !note.is_empty()),
        ),
        None => (name, None),
    }
}

#[derive(Default)]
struct Names {
    name: Vec<u8>,
    folder: Vec<u8>,
}

impl Names {
    /// The whole path, with `/` between folders.
    fn join(self) -> Vec<u8> {
        let mut path = self.folder;
        for byte in &mut path {
            // Extended headers use FF between folders.
            if *byte == 0xFF {
                *byte = b'/';
            }
        }
        if !path.is_empty() && !path.ends_with(b"/") {
            path.push(b'/');
        }
        path.extend(
            self.name
                .into_iter()
                .map(|byte| if byte == b'\\' { b'/' } else { byte }),
        );
        path
    }
}
