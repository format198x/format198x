//! TR-DOS disk images. See the Sinclair Wiki's
//! [TR-DOS filesystem](https://sinclair.wiki.zxnet.co.uk/wiki/TR-DOS_filesystem)
//! page and the Kaitai Struct grammar `tr_dos_image.ksy` in
//! `kaitai_struct_formats`.

mod edit;
mod hobeta;
mod pack;

use std::fmt;

pub use edit::{Disk, EditError, Entry};
pub use hobeta::hobeta_header;
pub use pack::{File, PackError, pack_files};

pub const SECTOR_SIZE: usize = 256;
pub const SECTORS_PER_TRACK: usize = 16;
const INFO_SECTOR: usize = 8 * SECTOR_SIZE;
const DISK_TYPE: usize = INFO_SECTOR + 227;
const DISK_ID: usize = INFO_SECTOR + 231;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geometry {
    Tracks80DoubleSided,
    Tracks40DoubleSided,
    Tracks80SingleSided,
    Tracks40SingleSided,
}

impl Geometry {
    #[must_use]
    pub const fn tracks(self) -> u8 {
        match self {
            Self::Tracks80DoubleSided | Self::Tracks80SingleSided => 80,
            Self::Tracks40DoubleSided | Self::Tracks40SingleSided => 40,
        }
    }

    #[must_use]
    pub const fn sides(self) -> u8 {
        match self {
            Self::Tracks80DoubleSided | Self::Tracks40DoubleSided => 2,
            Self::Tracks80SingleSided | Self::Tracks40SingleSided => 1,
        }
    }

    #[must_use]
    pub fn image_size(self) -> usize {
        usize::from(self.tracks()) * usize::from(self.sides()) * SECTORS_PER_TRACK * SECTOR_SIZE
    }
}

/// A validated view of the original sectors, including reserved bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image<'a> {
    geometry: Geometry,
    bytes: &'a [u8],
}

impl<'a> Image<'a> {
    #[must_use]
    pub const fn geometry(self) -> Geometry {
        self.geometry
    }

    /// Return a raw sector given zero-based physical track, side and sector.
    #[must_use]
    pub fn sector(self, track: u8, side: u8, sector: u8) -> Option<&'a [u8; SECTOR_SIZE]> {
        if track >= self.geometry.tracks()
            || side >= self.geometry.sides()
            || usize::from(sector) >= SECTORS_PER_TRACK
        {
            return None;
        }
        let logical_track =
            usize::from(track) * usize::from(self.geometry.sides()) + usize::from(side);
        let offset = (logical_track * SECTORS_PER_TRACK + usize::from(sector)) * SECTOR_SIZE;
        self.bytes
            .get(offset..offset + SECTOR_SIZE)?
            .try_into()
            .ok()
    }

    #[must_use]
    pub const fn as_bytes(self) -> &'a [u8] {
        self.bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    MissingInformationSector,
    InvalidDiskId(u8),
    UnknownDiskType(u8),
    WrongImageSize {
        expected: usize,
        actual: usize,
    },
    /// A file in the directory has data past the end of a cut-short image.
    MissingFileData {
        /// The file's name, as the directory gives it.
        name: [u8; 8],
        /// The shortest image that would have all of the file.
        needed: usize,
        actual: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingInformationSector => f.write_str("missing TR-DOS information sector"),
            Self::InvalidDiskId(id) => write!(f, "invalid TR-DOS disk id {id:#04x}"),
            Self::UnknownDiskType(kind) => write!(f, "unknown TR-DOS disk type {kind:#04x}"),
            Self::WrongImageSize { expected, actual } => {
                write!(f, "TRD geometry requires {expected} bytes, got {actual}")
            }
            Self::MissingFileData {
                name,
                needed,
                actual,
            } => write!(
                f,
                "TR-DOS file \"{}\" needs {needed} bytes of the image, got {actual}",
                name.trim_ascii_end().escape_ascii()
            ),
        }
    }
}
impl std::error::Error for Error {}

/// Decode a full-size TRD image. [`Disk::from_bytes`] also reads one whose
/// unused end has been left out.
///
/// # Errors
///
/// Returns an error for a missing or invalid information sector or an image
/// whose length does not match its recorded geometry.
pub fn decode(bytes: &[u8]) -> Result<Image<'_>, Error> {
    let geometry = geometry(bytes)?;
    let expected = geometry.image_size();
    if bytes.len() != expected {
        return Err(Error::WrongImageSize {
            expected,
            actual: bytes.len(),
        });
    }
    Ok(Image { geometry, bytes })
}

/// The geometry in the information sector.
fn geometry(bytes: &[u8]) -> Result<Geometry, Error> {
    if bytes.len() < INFO_SECTOR + SECTOR_SIZE {
        return Err(Error::MissingInformationSector);
    }
    let id = bytes[DISK_ID];
    if id != 0x10 {
        return Err(Error::InvalidDiskId(id));
    }
    match bytes[DISK_TYPE] {
        0x16 => Ok(Geometry::Tracks80DoubleSided),
        0x17 => Ok(Geometry::Tracks40DoubleSided),
        0x18 => Ok(Geometry::Tracks80SingleSided),
        0x19 => Ok(Geometry::Tracks40SingleSided),
        kind => Err(Error::UnknownDiskType(kind)),
    }
}

/// The directory of an image that may be cut short, deleted files included, up
/// to its end marker. Many images leave out the sectors after the last file,
/// which [`decode`] rejects.
///
/// An entry may name data the image does not have: check [`Entry::offset`] and
/// the file's length against it.
///
/// # Errors
///
/// Returns an error for a missing or invalid information sector.
pub fn directory(bytes: &[u8]) -> Result<impl Iterator<Item = Entry> + '_, Error> {
    if bytes.len() < INFO_SECTOR + SECTOR_SIZE {
        return Err(Error::MissingInformationSector);
    }
    match bytes[DISK_ID] {
        0x10 => Ok(edit::entries(bytes)),
        id => Err(Error::InvalidDiskId(id)),
    }
}

/// Write the validated image byte for byte.
#[must_use]
pub fn encode(image: Image<'_>) -> Vec<u8> {
    image.as_bytes().to_vec()
}
