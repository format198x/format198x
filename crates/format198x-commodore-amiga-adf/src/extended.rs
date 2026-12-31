//! Extended ADF: UAE's ADF with a table of tracks, some of them raw.
//!
//! There is no published specification beyond UAE itself. The layout here is
//! the one described by the comments and read by the code of UAE's `disk.c`
//! (Bernd Schmidt, Toni Wilen and others; read in WinUAE's `disk.cpp`), checked
//! against RetroVault's `EADFFile.cpp` (Dirk W. Hoffmann) in vAmiga. Every
//! number is big-endian.
//!
//! `UAE-1ADF`:
//!
//! | Offset | Size | Holds |
//! |---|---|---|
//! | 0 | 8 | `UAE-1ADF` |
//! | 8 | 2 | reserved |
//! | 10 | 2 | number of tracks |
//! | 12 | 12 each | one entry per track, cylinder 0 head 0 first, then head 1 |
//! | after the table | | each track's bytes, in the same order |
//!
//! Each entry holds a reserved word, the track type (0 for AmigaDOS sectors, 1
//! for raw MFM, with the number of revolutions minus one in the upper byte),
//! the bytes stored for the track, and the track's length in bits.
//!
//! `UAE--ADF`, the older form, has 160 entries of four bytes straight after the
//! signature: the sync word (0 for AmigaDOS sectors) and the bytes stored. The
//! bytes are what followed the sync word on the disk.

use crate::error::Error;
use crate::geometry::DD;
use crate::layout::BSIZE;

const SIGNATURE: &[u8] = b"UAE-1ADF";
const OLD_SIGNATURE: &[u8] = b"UAE--ADF";
/// Tracks in a `UAE--ADF` image, which stores no count.
const OLD_TRACKS: usize = 160;
/// Two sides of the 84 cylinders an Amiga drive can reach.
const MAX_TRACKS: usize = 168;
/// The sectors of one double-density AmigaDOS track.
const SECTOR_BYTES: usize = DD.sectors_per_track as usize * BSIZE;
/// UAE takes a track with more bytes than this to be high-density.
const DD_TRACK_LIMIT: usize = 20_000;

/// One track of an [`ExtendedAdf`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtendedTrack<'a> {
    /// The 11 decoded sectors of an AmigaDOS track, as an ordinary ADF holds
    /// them.
    Sectors(&'a [u8]),
    /// The bits of the track as they lie on the disk, clock bits included,
    /// first bit in the top bit of `data[0]`.
    Raw {
        /// A word that comes before `data` on the disk. Only `UAE--ADF` images
        /// store it apart. It is not counted in `bits`.
        sync: Option<u16>,
        /// The stored bits, padded to a whole byte.
        data: &'a [u8],
        /// How many bits of `data` belong to the track. It need not be a
        /// multiple of 8.
        bits: u32,
    },
    /// Nothing was recorded for this track.
    Unformatted,
}

/// A read-only view of an extended ADF, in UAE's `UAE-1ADF` or `UAE--ADF` form.
///
/// An ordinary ADF keeps only the decoded sectors of AmigaDOS tracks. This form
/// can also keep a track as raw MFM, so it can hold a disk with a non-standard
/// sync word, a long track or a format of its own.
///
/// [`open`](Self::open) checks the whole image: each track must lie inside the
/// file. High-density images, and raw tracks holding more than one revolution,
/// are refused with [`Error::UnsupportedExtendedAdf`].
///
/// ```
/// use format198x_commodore_amiga_adf::{ExtendedAdf, ExtendedTrack};
///
/// let mut image = b"UAE-1ADF\0\0\0\x01".to_vec();        // one track
/// image.extend([0, 0, 0, 1, 0, 0, 0, 4, 0, 0, 0, 30]);   // raw: 4 bytes, 30 bits
/// image.extend([0x44, 0x89, 0xAA, 0xA8]);
///
/// let disk = ExtendedAdf::open(&image).unwrap();
/// let Some(ExtendedTrack::Raw { data, bits, .. }) = disk.track(0, 0) else {
///     panic!("a raw track");
/// };
/// assert_eq!((data.len(), bits), (4, 30));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedAdf<'a> {
    tracks: Vec<ExtendedTrack<'a>>,
}

impl<'a> ExtendedAdf<'a> {
    /// Whether the leading bytes are an extended ADF's, in either form.
    #[must_use]
    pub fn is_extended(bytes: &[u8]) -> bool {
        bytes.starts_with(SIGNATURE) || bytes.starts_with(OLD_SIGNATURE)
    }

    /// Open an extended ADF, checking every track.
    pub fn open(bytes: &'a [u8]) -> Result<Self, Error> {
        let tracks = if bytes.starts_with(SIGNATURE) {
            read_tracks(bytes)?
        } else if bytes.starts_with(OLD_SIGNATURE) {
            read_old_tracks(bytes)?
        } else {
            return Err(corrupt(None, "no UAE-1ADF or UAE--ADF signature"));
        };
        Ok(Self { tracks })
    }

    /// Every track, cylinder 0 head 0 first, then cylinder 0 head 1.
    #[must_use]
    pub fn tracks(&self) -> &[ExtendedTrack<'a>] {
        &self.tracks
    }

    /// The track at a cylinder and head, or `None` past the end of the image.
    #[must_use]
    pub fn track(&self, cyl: u16, head: u8) -> Option<ExtendedTrack<'a>> {
        if head > 1 {
            return None;
        }
        self.tracks
            .get(usize::from(cyl) * 2 + usize::from(head))
            .copied()
    }
}

fn corrupt(track: Option<u16>, what: &'static str) -> Error {
    Error::CorruptExtendedAdf { track, what }
}

fn unsupported(track: Option<u16>, what: &'static str) -> Error {
    Error::UnsupportedExtendedAdf { track, what }
}

/// Take the next track's bytes from the front of `rest`.
fn take<'a>(rest: &mut &'a [u8], len: usize, track: Option<u16>) -> Result<&'a [u8], Error> {
    let (data, after) = rest
        .split_at_checked(len)
        .ok_or(corrupt(track, "its data runs past the end of the file"))?;
    *rest = after;
    Ok(data)
}

fn sectors(data: &[u8], track: Option<u16>) -> Result<ExtendedTrack<'_>, Error> {
    if data.is_empty() {
        return Ok(ExtendedTrack::Unformatted);
    }
    // UAE pads the sectors to the length of a raw track, so that a raw track
    // can replace them.
    data.get(..SECTOR_BYTES)
        .map(ExtendedTrack::Sectors)
        .ok_or(corrupt(track, "an AmigaDOS track needs 5632 bytes"))
}

fn read_tracks(bytes: &[u8]) -> Result<Vec<ExtendedTrack<'_>>, Error> {
    const TABLE: usize = 12;
    const ENTRY: usize = 12;
    let count = bytes
        .get(10..TABLE)
        .and_then(|count| <[u8; 2]>::try_from(count).ok())
        .map(u16::from_be_bytes)
        .ok_or(corrupt(None, "the header is cut short"))?;
    let entries = usize::from(count);
    if entries == 0 {
        return Err(corrupt(None, "it has no tracks"));
    }
    if entries > MAX_TRACKS {
        return Err(unsupported(None, "it has more than 168 tracks"));
    }
    let table = bytes
        .get(TABLE..TABLE + entries * ENTRY)
        .ok_or(corrupt(None, "the track table is cut short"))?;
    let mut rest = &bytes[TABLE + entries * ENTRY..];

    let mut tracks = Vec::with_capacity(entries);
    for (number, entry) in (0..count).zip(table.as_chunks::<ENTRY>().0) {
        let track = Some(number);
        let [_, _, revolutions, kind, l0, l1, l2, l3, b0, b1, b2, b3] = *entry;
        let len = u32::from_be_bytes([l0, l1, l2, l3]);
        let bits = u32::from_be_bytes([b0, b1, b2, b3]);
        let len = usize::try_from(len).unwrap_or(usize::MAX);
        let data = take(&mut rest, len, track)?;
        if u64::from(bits) > data.len() as u64 * 8 {
            return Err(corrupt(track, "its bit length is more than its data"));
        }
        tracks.push(match kind {
            0 => {
                if data.len() > DD_TRACK_LIMIT || bits as usize == 2 * SECTOR_BYTES * 8 {
                    return Err(unsupported(track, HIGH_DENSITY));
                }
                sectors(data, track)?
            }
            // UAE makes a blank disk of raw tracks with a bit length of 0.
            1 if bits == 0 => ExtendedTrack::Unformatted,
            1 if revolutions != 0 => {
                return Err(unsupported(track, "it holds more than one revolution"));
            }
            1 => raw(None, data, bits, track)?,
            _ => {
                return Err(unsupported(track, "its type is neither AmigaDOS nor raw"));
            }
        });
    }
    Ok(tracks)
}

const HIGH_DENSITY: &str = "it is a high-density track";

fn raw(
    sync: Option<u16>,
    data: &[u8],
    bits: u32,
    track: Option<u16>,
) -> Result<ExtendedTrack<'_>, Error> {
    if bits < 16 {
        return Err(corrupt(track, "a raw track needs at least 16 bits"));
    }
    let bytes = bits.div_ceil(8) as usize;
    if bytes > DD_TRACK_LIMIT {
        return Err(unsupported(track, HIGH_DENSITY));
    }
    // `bits` was checked against `data`, so the slice is in range.
    let data = data.get(..bytes).unwrap_or(data);
    Ok(ExtendedTrack::Raw { sync, data, bits })
}

fn read_old_tracks(bytes: &[u8]) -> Result<Vec<ExtendedTrack<'_>>, Error> {
    const TABLE: usize = 8;
    const ENTRY: usize = 4;
    let table = bytes
        .get(TABLE..TABLE + OLD_TRACKS * ENTRY)
        .ok_or(corrupt(None, "the track table is cut short"))?;
    let mut rest = &bytes[TABLE + OLD_TRACKS * ENTRY..];

    let mut tracks = Vec::with_capacity(OLD_TRACKS);
    for (number, entry) in (0..).zip(table.as_chunks::<ENTRY>().0) {
        let track = Some(number);
        let [sync_high, sync_low, len_high, len_low] = *entry;
        let sync = u16::from_be_bytes([sync_high, sync_low]);
        let len = u16::from_be_bytes([len_high, len_low]);
        let data = take(&mut rest, usize::from(len), track)?;
        tracks.push(if sync == 0 {
            sectors(data, track)?
        } else if data.is_empty() {
            ExtendedTrack::Unformatted
        } else {
            raw(Some(sync), data, u32::from(len) * 8, track)?
        });
    }
    Ok(tracks)
}
