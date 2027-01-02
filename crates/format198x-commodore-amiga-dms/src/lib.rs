//! Amiga **DMS** archives, made by Disk Masher.
//!
//! DMS packed a whole floppy disk into one file, so that it could be sent by modem. Most
//! Amiga demos and disk magazines were passed round this way. [`Archive::read`] unpacks an
//! archive into the disk it was made from, as the bytes of an ADF.
//!
//! ```
//! use format198x_commodore_amiga_dms::Archive;
//!
//! # let bytes = include_bytes!("../tests/fixtures/heavy-2.dms");
//! let archive = Archive::read(bytes)?;
//! assert_eq!(archive.disk.len(), 901_120);
//! # Ok::<(), format198x_commodore_amiga_dms::Error>(())
//! ```
//!
//! # Where the format comes from
//!
//! DMS never had a published specification. The layout and algorithms here come from
//! **xDMS 1.3** (1999), by Andre Rodrigues de la Rocha, whose documentation says:
//!
//! > xDMS is released as public domain software. You can spread it, modify it and use it in
//! > any way you like. You can do anything with it without even asking me first.
//!
//! It credits LZHUF by Haruyasu Yoshizaki for Deep mode, Unix LHA by Masaru Oki for the
//! Heavy modes, and testdms by Bjorn Stenberg for the headers and the CRC. This crate was
//! written from those algorithms, and its code is its own.
//!
//! # Layout
//!
//! Numbers are big-endian. The archive's header is 56 bytes:
//!
//! ```text
//!  0  "DMS!"
//! 10  flags: 2 is encrypted, 4 is added to later
//! 16  first track
//! 18  last track
//! 50  kind of disk: 7 is an FMS archive, which isn't one
//! 54  CRC of bytes 4 to 53
//! ```
//!
//! Then each track has a header of 20 bytes, and its packed data:
//!
//! ```text
//!  0  "TR"
//!  2  number
//!  6  length of the packed data
//!  8  length once all but the runs are unpacked
//! 10  length once unpacked
//! 12  flags: 1 keeps the history for the next track, 2 and 4 are for the Heavy modes
//! 13  mode
//! 14  sum of the unpacked bytes
//! 16  CRC of the packed data
//! 18  CRC of this header
//! ```
//!
//! What DMS calls a track is a whole cylinder, both sides of the disk.

mod bits;
mod checks;
mod deep;
mod error;
mod heavy;
mod rle;
mod unpack;

pub use error::Error;

use unpack::{Failure, Packing, Unpacker};

/// What every archive starts with.
pub const MAGIC: [u8; 4] = *b"DMS!";

const HEADER: usize = 56;
const TRACK_HEADER: usize = 20;
const TRACK_MAGIC: [u8; 2] = *b"TR";

/// Every archive is of an 80-cylinder disk, even if it doesn't hold them all.
const TRACKS: u16 = 80;
/// The text of a `FILE_ID.DIZ` is stored as the track after the last.
const FILE_ID: u16 = TRACKS;
const BANNER: u16 = 0xFFFF;
/// Shorter tracks are boot blocks that bulletin boards added to advertise themselves. DMS
/// doesn't write them to the disk.
const LONGEST_ADVERT: usize = 2048;
/// More than the longest track DMS could pack, which is a high density one of 22,528.
const LONGEST_TRACK: usize = 32_000;
/// An archive can hold a track twice. This is well above any real one, and keeps the work a
/// small file can ask for within bounds.
const MOST_TRACKS: usize = 256;
const SECTOR: usize = 512;

const ENCRYPTED: u16 = 2;
const ADDED_TO: u16 = 4;
const FMS: u16 = 7;

/// Whether the file starts as a DMS archive does.
#[must_use]
pub fn is_dms(bytes: &[u8]) -> bool {
    bytes.starts_with(&MAGIC)
}

/// An archive, unpacked.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Archive {
    /// The whole disk, as in an ADF: 901,120 bytes, or 1,802,240 at high density. Any part
    /// that isn't in the archive is zeros.
    pub disk: Vec<u8>,
    /// The cylinders that aren't in the archive. Large disks were often sent in two halves.
    pub missing: Vec<u8>,
    /// The text DMS showed before unpacking, if there is one that can be read.
    pub banner: Option<Vec<u8>>,
    /// The description for bulletin boards, if there is one that can be read.
    pub file_id: Option<Vec<u8>>,
}

impl Archive {
    /// Unpacks an archive, and checks every checksum in it.
    ///
    /// # Errors
    ///
    /// If the archive is damaged, encrypted, or doesn't hold a disk. See [`Error`].
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        read(bytes, None)
    }

    /// Unpacks an archive that may be encrypted. An archive that isn't ignores the password.
    ///
    /// DMS's encryption is weak: only about the first 16 bytes depend on the password. A wrong
    /// one can go unnoticed if they hold the banner, and still give the right disk.
    ///
    /// # Errors
    ///
    /// As [`read`](Self::read), and if the password is wrong.
    pub fn read_with_password(bytes: &[u8], password: &[u8]) -> Result<Self, Error> {
        read(bytes, Some(password))
    }
}

fn read(bytes: &[u8], password: Option<&[u8]>) -> Result<Archive, Error> {
    if !is_dms(bytes) {
        return Err(Error::NotDms);
    }
    let (header, mut rest) = bytes.split_at_checked(HEADER).ok_or(Error::Truncated)?;
    if checks::crc(&header[4..54]) != word(header, 54) {
        return Err(Error::DamagedHeader);
    }
    if word(header, 50) == FMS {
        return Err(Error::NotADisk);
    }
    let flags = word(header, 10);
    let mut key = match password {
        _ if flags & ENCRYPTED == 0 => None,
        None => return Err(Error::Encrypted),
        Some(password) => Some(checks::crc(password)),
    };
    let encrypted = key.is_some();

    let mut tracks: Vec<Option<Vec<u8>>> = vec![None; usize::from(TRACKS)];
    let mut size = None;
    let (mut banner, mut file_id) = (None, None);
    let mut count = 0;
    let mut unpacker = Unpacker::new();

    // Anything that isn't a track ends the archive. Many have zeros or a text added there.
    while rest.starts_with(&TRACK_MAGIC) {
        let (header, after) = rest
            .split_at_checked(TRACK_HEADER)
            .ok_or(Error::Truncated)?;
        count += 1;
        if count > MOST_TRACKS {
            return Err(Error::TooManyTracks);
        }
        if checks::crc(&header[..18]) != word(header, 18) {
            return Err(Error::DamagedTrackHeader);
        }
        let number = word(header, 2);
        let how = Packing {
            mode: header[13],
            flags: header[12],
            middle: word(header, 8).into(),
            length: word(header, 10).into(),
        };
        if how.middle.max(how.length) > LONGEST_TRACK {
            return Err(Error::WrongTrackSize(number));
        }
        let (packed, after) = after
            .split_at_checked(word(header, 6).into())
            .ok_or(Error::Truncated)?;
        if checks::crc(packed) != word(header, 16) {
            return Err(Error::DamagedTrack(number));
        }
        rest = after;

        let mut packed = packed.to_vec();
        if let Some(key) = &mut key
            && number != FILE_ID
        {
            decrypt(&mut packed, key);
        }
        let damaged = if encrypted {
            Error::WrongPassword
        } else {
            Error::DamagedTrack(number)
        };
        let unpack = |unpacker: &mut Unpacker| {
            let data = unpacker.track(&packed, &how).map_err(|why| match why {
                Failure::Damaged => damaged,
                Failure::UnknownMode => Error::UnknownMode {
                    track: number,
                    mode: how.mode,
                },
            })?;
            if checks::sum(&data) == word(header, 14) {
                Ok(data)
            } else {
                Err(damaged)
            }
        };
        match number {
            // The texts have no part in the disk's history, and no damage to one is a reason
            // to refuse the disk.
            BANNER if banner.is_none() => banner = unpack(&mut Unpacker::new()).ok(),
            FILE_ID if file_id.is_none() => file_id = unpack(&mut Unpacker::new()).ok(),
            0..TRACKS if how.length > LONGEST_ADVERT => {
                if *size.get_or_insert(how.length) != how.length
                    || !how.length.is_multiple_of(SECTOR)
                {
                    return Err(Error::WrongTrackSize(number));
                }
                // DMS wrote each track to the disk as it came, so the last one stays.
                tracks[usize::from(number)] = Some(unpack(&mut unpacker)?);
            }
            _ => {}
        }
    }

    let size = size.ok_or(Error::NoTracks)?;
    let missing: Vec<u8> = (0..TRACKS as u8)
        .filter(|&number| tracks[usize::from(number)].is_none())
        .collect();
    // A file can be cut short just where a track ends. The header gives it away, unless
    // tracks were added later, when it can be wrong.
    if flags & ADDED_TO == 0 {
        let expected = word(header, 16)..=word(header, 18);
        if let Some(&number) = missing.iter().find(|&&n| expected.contains(&n.into())) {
            return Err(Error::MissingTrack(number.into()));
        }
    }
    let mut disk = Vec::with_capacity(size * usize::from(TRACKS));
    for (number, track) in tracks.into_iter().enumerate() {
        // Some tools add a boot block that stops short of the end of its track.
        disk.extend(track.unwrap_or_default());
        disk.resize((number + 1) * size, 0);
    }
    Ok(Archive {
        disk,
        missing,
        banner,
        file_id,
    })
}

/// Each byte changes the key for the ones after it.
fn decrypt(data: &mut [u8], key: &mut u16) {
    for byte in data {
        let encrypted = *byte;
        *byte ^= *key as u8;
        *key = (*key >> 1).wrapping_add(encrypted.into());
    }
}

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([bytes[at], bytes[at + 1]])
}
