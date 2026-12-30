use std::fmt;

use crate::pack::{DIRECTORY_LENGTH, ENTRY_LENGTH, MAX_FILES, location, pack_files};
use crate::{
    Error, Geometry, INFO_SECTOR, Image, SECTOR_SIZE, SECTORS_PER_TRACK, decode, geometry,
};

/// Where the first free sector is recorded, its sector and then its track.
const FIRST_FREE: usize = INFO_SECTOR + 225;
const FILE_COUNT: usize = INFO_SECTOR + 228;
const FREE_SECTORS: usize = INFO_SECTOR + 229;
const DELETED_COUNT: usize = INFO_SECTOR + 244;

/// A disk whose files can be changed, as TR-DOS changes them.
///
/// Files stay in directory order on the disk, one after another. A deleted
/// file keeps its place and its sectors unless it is the last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    geometry: Geometry,
    bytes: Vec<u8>,
}

/// A place in a disk's directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The 16 bytes on the disk: the name and type, the start address, the
    /// length, the number of sectors, and the first sector and logical track.
    /// A deleted file's first byte is 1.
    pub bytes: [u8; 16],
}

impl Entry {
    /// Whether the file has been deleted.
    #[must_use]
    pub const fn is_deleted(&self) -> bool {
        self.bytes[0] == 1
    }

    /// How many sectors the file has.
    #[must_use]
    pub const fn sectors(&self) -> u8 {
        self.bytes[13]
    }

    /// The file's length in bytes, as the directory gives it.
    #[must_use]
    pub const fn length(&self) -> u16 {
        u16::from_le_bytes([self.bytes[11], self.bytes[12]])
    }

    /// Where the file starts, in bytes from the start of the image.
    #[must_use]
    pub fn offset(&self) -> usize {
        self.start() * SECTOR_SIZE
    }

    /// The shortest image that has all of the file: the start of each of its
    /// sectors, and as much of them as its length covers. An image can stop
    /// partway through the last sector.
    fn needed(&self) -> usize {
        let sectors = usize::from(self.sectors()) * SECTOR_SIZE;
        if sectors == 0 {
            return 0;
        }
        let last = sectors - SECTOR_SIZE + 1;
        self.offset() + usize::from(self.length()).clamp(last, sectors)
    }

    /// Where the file starts, in sectors from the start of the disk.
    fn start(&self) -> usize {
        logical(self.bytes[14], self.bytes[15])
    }
}

/// Why a disk could not be changed. The disk is left as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditError {
    /// The directory already has 128 entries.
    DirectoryFull,
    /// There are too few free sectors.
    DiskFull,
    /// There is no such entry, or it has been deleted.
    NoSuchFile,
    /// The name's first byte marks a deleted file or the directory's end.
    InactiveEntry,
    /// The data does not end in the last of the sectors declared for it.
    DataLength {
        /// The number of sectors declared.
        sectors: usize,
        /// The number of bytes given.
        actual: usize,
    },
    /// The file would have more than 255 sectors.
    FileTooLong,
    /// The directory and the disk information disagree.
    Inconsistent,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectoryFull => f.write_str("TR-DOS directory can hold at most 128 files"),
            Self::DiskFull => f.write_str("not enough free sectors on the TR-DOS disk"),
            Self::NoSuchFile => f.write_str("no such file on the TR-DOS disk"),
            Self::InactiveEntry => {
                f.write_str("the file name has a deleted or end-of-directory marker")
            }
            Self::DataLength { sectors, actual } => {
                write!(f, "{actual} bytes do not fill {sectors} sectors")
            }
            Self::FileTooLong => f.write_str("a TR-DOS file can have at most 255 sectors"),
            Self::Inconsistent => f.write_str("the TR-DOS directory is inconsistent"),
        }
    }
}

impl std::error::Error for EditError {}

impl Disk {
    /// An empty disk. The label is in its on-disk encoding, padded with
    /// spaces by convention.
    #[must_use]
    pub fn new(geometry: Geometry, label: [u8; 8]) -> Self {
        let bytes = pack_files(geometry, label, &[]).unwrap_or_default();
        Self { geometry, bytes }
    }

    /// Reads an image that may be cut short: many leave out the unused end of
    /// the disk. The missing sectors are read as zeros.
    ///
    /// # Errors
    ///
    /// Returns an error for everything [`decode`] refuses, except an image
    /// that is too short but still has the whole first track. Such an image is
    /// refused only if it lacks data of a file in the directory. Deleted files
    /// are not checked.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let geometry = geometry(bytes)?;
        let size = geometry.image_size();
        if !(SECTORS_PER_TRACK * SECTOR_SIZE..size).contains(&bytes.len()) {
            return decode(bytes).map(Self::from);
        }
        for entry in entries(bytes).filter(|entry| !entry.is_deleted()) {
            let needed = entry.needed();
            if needed > bytes.len() {
                let [name @ .., _, _, _, _, _, _, _, _] = entry.bytes;
                return Err(Error::MissingFileData {
                    name,
                    needed,
                    actual: bytes.len(),
                });
            }
        }
        let mut full = vec![0; size];
        full[..bytes.len()].copy_from_slice(bytes);
        Ok(Self {
            geometry,
            bytes: full,
        })
    }

    /// The disk as an image.
    #[must_use]
    pub fn image(&self) -> Image<'_> {
        Image {
            geometry: self.geometry,
            bytes: &self.bytes,
        }
    }

    /// The directory, deleted files included, up to its end marker.
    pub fn entries(&self) -> impl Iterator<Item = Entry> + '_ {
        entries(&self.bytes)
    }

    /// Adds a file after the others and returns its place in the directory.
    ///
    /// `header` is its directory entry up to the sector and track, which are
    /// filled in. `data` ends in the last of the sectors the header declares;
    /// whatever was in the rest of that sector stays there.
    ///
    /// # Errors
    ///
    /// Returns an error if the directory or the disk is full, the name marks
    /// no file, or `data` does not fit the sectors declared.
    pub fn add(&mut self, header: &[u8; 14], data: &[u8]) -> Result<usize, EditError> {
        if header[0] < 2 {
            return Err(EditError::InactiveEntry);
        }
        let sectors = usize::from(header[13]);
        check_length(sectors, data)?;
        let index = self.entries().count();
        if index != usize::from(self.bytes[FILE_COUNT]) {
            return Err(EditError::Inconsistent);
        }
        if index == MAX_FILES {
            return Err(EditError::DirectoryFull);
        }
        let start = self.first_free();
        self.take(sectors)?;
        self.write(start, data);
        let entry = &mut self.bytes[index * ENTRY_LENGTH..][..ENTRY_LENGTH];
        entry[..14].copy_from_slice(header);
        entry[14..].copy_from_slice(&location(start));
        self.bytes[FILE_COUNT] += 1;
        Ok(index)
    }

    /// Deletes the file at `index` in the directory.
    ///
    /// The last file goes completely, and its sectors are free again. Any
    /// other keeps its place, marked as deleted, and its sectors are lost
    /// until the disk is tidied.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such file, or if the last file's
    /// sectors do not end where the free ones start.
    pub fn delete(&mut self, index: usize) -> Result<(), EditError> {
        let entry = self.live(index)?;
        if index + 1 != usize::from(self.bytes[FILE_COUNT]) {
            self.bytes[index * ENTRY_LENGTH] = 1;
            self.bytes[DELETED_COUNT] = self.bytes[DELETED_COUNT].saturating_add(1);
            return Ok(());
        }
        let sectors = usize::from(entry.sectors());
        if entry.start() + sectors != self.first_free() {
            return Err(EditError::Inconsistent);
        }
        let free = self.free_sectors() + sectors;
        self.set_free(entry.start(), free)?;
        self.bytes[index * ENTRY_LENGTH] = 0;
        self.bytes[FILE_COUNT] -= 1;
        Ok(())
    }

    /// Adds `data` to the end of the file at `index`, in new sectors, and
    /// moves the files after it along. The length in its directory entry
    /// stays as it was. As in [`add`](Self::add), the rest of the last sector
    /// keeps what was there.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such file, `data` is empty, the file
    /// or the disk would be too full, or the files are not on the disk in
    /// directory order.
    pub fn append(&mut self, index: usize, data: &[u8]) -> Result<(), EditError> {
        let entry = self.live(index)?;
        let more = data.len().div_ceil(SECTOR_SIZE);
        check_length(more, data)?;
        let sectors = u8::try_from(usize::from(entry.sectors()) + more)
            .map_err(|_| EditError::FileTooLong)?;
        let end = entry.start() + usize::from(entry.sectors());
        let free = self.first_free();
        let ordered = |(place, other): (usize, Entry)| {
            place == index || (place < index) == (other.start() < entry.start())
        };
        if end > free || !self.entries().enumerate().all(ordered) {
            return Err(EditError::Inconsistent);
        }
        let after: Vec<(usize, [u8; 2])> = self
            .entries()
            .enumerate()
            .skip(index + 1)
            .map(|(place, other)| (place, location(other.start() + more)))
            .collect();
        self.take(more)?;
        self.bytes.copy_within(
            end * SECTOR_SIZE..free * SECTOR_SIZE,
            (end + more) * SECTOR_SIZE,
        );
        self.write(end, data);
        for (place, at) in after {
            self.bytes[place * ENTRY_LENGTH + 14..][..2].copy_from_slice(&at);
        }
        self.bytes[index * ENTRY_LENGTH + 13] = sectors;
        Ok(())
    }

    fn live(&self, index: usize) -> Result<Entry, EditError> {
        self.entries()
            .nth(index)
            .filter(|entry| !entry.is_deleted())
            .ok_or(EditError::NoSuchFile)
    }

    fn first_free(&self) -> usize {
        logical(self.bytes[FIRST_FREE], self.bytes[FIRST_FREE + 1])
    }

    fn free_sectors(&self) -> usize {
        usize::from(u16::from_le_bytes([
            self.bytes[FREE_SECTORS],
            self.bytes[FREE_SECTORS + 1],
        ]))
    }

    fn set_free(&mut self, first: usize, count: usize) -> Result<(), EditError> {
        let count = u16::try_from(count).map_err(|_| EditError::Inconsistent)?;
        self.bytes[FIRST_FREE..FIRST_FREE + 2].copy_from_slice(&location(first));
        self.bytes[FREE_SECTORS..FREE_SECTORS + 2].copy_from_slice(&count.to_le_bytes());
        Ok(())
    }

    /// Takes the next `sectors` free sectors.
    fn take(&mut self, sectors: usize) -> Result<(), EditError> {
        let first = self.first_free();
        let free = self.free_sectors();
        if sectors > free {
            return Err(EditError::DiskFull);
        }
        // The first track holds the directory, not files.
        if first < SECTORS_PER_TRACK || (first + sectors) * SECTOR_SIZE > self.bytes.len() {
            return Err(EditError::Inconsistent);
        }
        self.set_free(first + sectors, free - sectors)
    }

    fn write(&mut self, sector: usize, data: &[u8]) {
        self.bytes[sector * SECTOR_SIZE..][..data.len()].copy_from_slice(data);
    }
}

impl From<Image<'_>> for Disk {
    fn from(image: Image<'_>) -> Self {
        Self {
            geometry: image.geometry,
            bytes: image.bytes.to_vec(),
        }
    }
}

/// The directory at the start of `image`, up to its end marker.
pub(crate) fn entries(image: &[u8]) -> impl Iterator<Item = Entry> + '_ {
    let (entries, _) = image[..DIRECTORY_LENGTH].as_chunks::<ENTRY_LENGTH>();
    entries
        .iter()
        .take_while(|bytes| bytes[0] != 0)
        .map(|bytes| Entry { bytes: *bytes })
}

fn check_length(sectors: usize, data: &[u8]) -> Result<(), EditError> {
    if data.is_empty() || data.len().div_ceil(SECTOR_SIZE) != sectors {
        return Err(EditError::DataLength {
            sectors,
            actual: data.len(),
        });
    }
    Ok(())
}

fn logical(sector: u8, track: u8) -> usize {
    usize::from(track) * SECTORS_PER_TRACK + usize::from(sector)
}
