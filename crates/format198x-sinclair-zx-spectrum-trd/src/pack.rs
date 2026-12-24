use std::fmt;

use crate::{DISK_ID, DISK_TYPE, Geometry, INFO_SECTOR, SECTOR_SIZE, SECTORS_PER_TRACK};

pub(crate) const DIRECTORY_LENGTH: usize = 8 * SECTOR_SIZE;
pub(crate) const ENTRY_LENGTH: usize = 16;
pub(crate) const MAX_FILES: usize = DIRECTORY_LENGTH / ENTRY_LENGTH;

/// A live TR-DOS file with its directory metadata and whole data sectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File<'a> {
    /// The directory entry up to its on-disk sector and logical track.
    pub header: &'a [u8; 14],
    /// Sector data in file order, including padding in the final sector.
    pub sectors: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackError {
    DirectoryFull,
    DiskFull,
    InactiveEntry {
        file: usize,
    },
    SectorLength {
        file: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectoryFull => f.write_str("TR-DOS directory can hold at most 128 files"),
            Self::DiskFull => f.write_str("files exceed the TR-DOS disk capacity"),
            Self::InactiveEntry { file } => {
                write!(f, "file {file} has a deleted or end-of-directory marker")
            }
            Self::SectorLength {
                file,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "file {file} requires {expected} sector bytes, got {actual}"
                )
            }
        }
    }
}

impl std::error::Error for PackError {}

/// Pack files consecutively after the first logical track, preserving their metadata.
///
/// The caller supplies the eight-byte label in its on-disk encoding. Short labels
/// are conventionally space-padded. The returned image has blank unused sectors.
///
/// # Errors
///
/// Returns an error if the records exceed the catalogue or disk capacity, use
/// deleted or terminator names, or disagree with their declared sector counts.
pub fn pack_files(
    geometry: Geometry,
    label: [u8; 8],
    files: &[File<'_>],
) -> Result<Vec<u8>, PackError> {
    if files.len() > MAX_FILES {
        return Err(PackError::DirectoryFull);
    }
    let total_sectors = geometry.image_size() / SECTOR_SIZE;
    let mut first_free = SECTORS_PER_TRACK;
    for (index, file) in files.iter().enumerate() {
        if file.header[0] < 2 {
            return Err(PackError::InactiveEntry { file: index });
        }
        let expected = usize::from(file.header[13]) * SECTOR_SIZE;
        if file.sectors.len() != expected {
            return Err(PackError::SectorLength {
                file: index,
                expected,
                actual: file.sectors.len(),
            });
        }
        first_free += expected / SECTOR_SIZE;
    }
    if first_free > total_sectors {
        return Err(PackError::DiskFull);
    }

    let mut bytes = vec![0; geometry.image_size()];
    let mut sector = SECTORS_PER_TRACK;
    for (index, file) in files.iter().enumerate() {
        let start = index * ENTRY_LENGTH;
        let entry = &mut bytes[start..start + ENTRY_LENGTH];
        entry[..14].copy_from_slice(file.header);
        entry[14..].copy_from_slice(&location(sector));

        let start = sector * SECTOR_SIZE;
        bytes[start..start + file.sectors.len()].copy_from_slice(file.sectors);
        sector += file.sectors.len() / SECTOR_SIZE;
    }

    bytes[INFO_SECTOR + 225..INFO_SECTOR + 227].copy_from_slice(&location(first_free));
    bytes[DISK_TYPE] = match geometry {
        Geometry::Tracks80DoubleSided => 0x16,
        Geometry::Tracks40DoubleSided => 0x17,
        Geometry::Tracks80SingleSided => 0x18,
        Geometry::Tracks40SingleSided => 0x19,
    };
    // There are at most 128 entries and 2,560 sectors.
    bytes[INFO_SECTOR + 228] = files.len() as u8;
    bytes[INFO_SECTOR + 229..INFO_SECTOR + 231]
        .copy_from_slice(&((total_sectors - first_free) as u16).to_le_bytes());
    bytes[DISK_ID] = 0x10;
    bytes[INFO_SECTOR + 234..INFO_SECTOR + 243].fill(b' ');
    bytes[INFO_SECTOR + 245..INFO_SECTOR + 253].copy_from_slice(&label);
    Ok(bytes)
}

pub(crate) fn location(logical_sector: usize) -> [u8; 2] {
    // A logical track contains 16 sectors. The largest disk has 160 tracks.
    [
        (logical_sector % SECTORS_PER_TRACK) as u8,
        (logical_sector / SECTORS_PER_TRACK) as u8,
    ]
}
