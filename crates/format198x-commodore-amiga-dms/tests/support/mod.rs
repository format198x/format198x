//! The disk that the fixtures were made from, and archives built by hand.
// Each test program uses some of this.
#![allow(dead_code)]

/// The bytes in one DMS track of a double density disk.
pub const TRACK: usize = 11_264;

/// An 80-track disk. The tracks take turns at text, sparse bytes, long runs, noise, pieces
/// of earlier tracks, and the byte that marks a run.
pub fn disk() -> Vec<u8> {
    const WORDS: [&[u8]; 12] = [
        b"AMIGA", b"disk", b"track", b"copper", b"blitter", b"sprite", b"the ", b"and ", b"of ",
        b"a ", b"\n", b". ",
    ];
    let mut seed = 0x1988_u64;
    let mut random = |below: usize| {
        seed = (seed * 1_103_515_245 + 12_345) & 0x7FFF_FFFF;
        (seed >> 8) as usize % below
    };
    let mut disk = Vec::new();
    for track in 0..80 {
        let kind = track % 6;
        let length = [6000, 1500, TRACK, 1200, 4000, 1000][kind];
        let mut data = Vec::new();
        while data.len() < length {
            match kind {
                0 => data.extend(WORDS[random(WORDS.len())]),
                1 => data.push((random(256) & random(256) & random(256)) as u8),
                2 => {
                    let byte = random(4) as u8 * 0x30;
                    data.resize(data.len() + 1 + random(700), byte);
                }
                3 => data.push(random(256) as u8),
                4 => {
                    let at = random(disk.len() - 300);
                    data.extend(&disk[at..at + 4 + random(250)]);
                }
                _ => data.push(match random(3) {
                    0 => random(256) as u8,
                    _ => 0x90,
                }),
            }
        }
        data.resize(TRACK, 0);
        disk.extend(data);
    }
    disk
}

/// An archive's header, with nothing after it.
pub fn header(flags: u16, first: u16, last: u16) -> Vec<u8> {
    let mut header = vec![0; 56];
    header[..4].copy_from_slice(b"DMS!");
    put(&mut header, 10, flags);
    put(&mut header, 16, first);
    put(&mut header, 18, last);
    put(&mut header, 50, 1);
    seal_header(&mut header);
    header
}

pub fn seal_header(archive: &mut [u8]) {
    let crc = crc(&archive[4..54]);
    put(archive, 54, crc);
}

/// One track, packed as the caller says.
pub struct Track<'a> {
    pub number: u16,
    pub mode: u8,
    pub flags: u8,
    pub packed: &'a [u8],
    pub middle: usize,
    /// What it should unpack to.
    pub data: &'a [u8],
}

impl Track<'_> {
    pub fn write(&self) -> Vec<u8> {
        let mut out = vec![0; 20];
        out[..2].copy_from_slice(b"TR");
        put(&mut out, 2, self.number);
        put(&mut out, 6, self.packed.len() as u16);
        put(&mut out, 8, self.middle as u16);
        put(&mut out, 10, self.data.len() as u16);
        out[12] = self.flags;
        out[13] = self.mode;
        let sum = self
            .data
            .iter()
            .fold(0_u16, |sum, &byte| sum.wrapping_add(byte.into()));
        put(&mut out, 14, sum);
        put(&mut out, 16, crc(self.packed));
        let crc = crc(&out[..18]);
        put(&mut out, 18, crc);
        out.extend(self.packed);
        out
    }
}

/// A track that isn't packed.
pub fn plain(number: u16, data: &[u8]) -> Vec<u8> {
    Track {
        number,
        mode: 0,
        flags: 0,
        packed: data,
        middle: data.len(),
        data,
    }
    .write()
}

pub fn put(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

pub fn crc(data: &[u8]) -> u16 {
    let mut crc = 0_u16;
    for &byte in data {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            let low = crc & 1;
            crc >>= 1;
            if low == 1 {
                crc ^= 0xA001;
            }
        }
    }
    crc
}
