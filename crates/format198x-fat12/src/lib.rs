//! FAT12 floppy disk images.
//!
//! MS-DOS, MSX and Atari ST floppies share this layout: a boot sector, one or more copies
//! of the file table, the root directory, then the files. [`Disk::read`] lists and reads the
//! files in the root directory, and [`Disk::write`] makes an image from a list of files.
//!
//! ```
//! use format198x_fat12::{Disk, File, Layout};
//!
//! let mut disk = Disk::new(Layout::SINGLE_SIDED_360K);
//! disk.files.push(File::new("README.TXT", b"Hello".to_vec())?);
//! let image = disk.write()?;
//! assert_eq!(image.len(), 360 * 1024);
//! assert_eq!(Disk::read(&image)?, disk);
//! # Ok::<(), format198x_fat12::Error>(())
//! ```
//!
//! The boot sector's code belongs to the machine, so the caller supplies it in
//! [`Disk::boot`]. Subfolders are named but not read, and long file names are ignored.

mod error;
mod layout;

pub use error::Error;
pub use layout::Layout;

use layout::{DESCRIPTION, u16_at};

/// The bytes in a sector.
pub const SECTOR_LENGTH: usize = 512;

const ENTRY_LENGTH: usize = 32;
const DELETED: u8 = 0xE5;
/// Stands for a first letter of `$E5`, which would otherwise mark the entry deleted.
const ESCAPED: u8 = 0x05;
const LABEL: u8 = 0x08;
const FOLDER: u8 = 0x10;
const LONG_NAME: u8 = 0x0F;
/// The highest cluster number that can hold a file.
const LAST_CLUSTER: usize = 0xFEF;
const END_OF_FILE: u16 = 0xFFF;

/// One file in the root directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Eight letters of name and three of extension, padded with spaces.
    pub name: [u8; 11],
    /// Read-only is 1, hidden 2, system 4 and archive 32.
    pub attributes: u8,
    /// Hours, minutes and pairs of seconds, in 5, 6 and 5 bits.
    pub time: u16,
    /// Years since 1980, month and day, in 7, 4 and 5 bits.
    pub date: u16,
    /// What the file holds.
    pub data: Vec<u8>,
}

impl File {
    /// A file with no attributes, dated 1 January 1980.
    ///
    /// # Errors
    ///
    /// [`Error::BadName`] if the name isn't up to eight letters, with an optional dot and
    /// up to three more, in capitals, digits and the punctuation MS-DOS allows.
    pub fn new(name: &str, data: Vec<u8>) -> Result<Self, Error> {
        Ok(Self {
            name: pack_name(name).ok_or_else(|| Error::BadName(name.to_owned()))?,
            attributes: 0,
            time: 0,
            date: 0x21,
            data,
        })
    }

    /// The name as it is typed, such as `AUTOEXEC.BAS`.
    #[must_use]
    pub fn full_name(&self) -> String {
        full_name(&self.name)
    }
}

/// A disk's boot sector, label and root directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    /// The disk's size and where its parts are.
    pub layout: Layout,
    /// The boot sector. Bytes 11 to 27 describe the layout, so they are zero here and
    /// filled in when the disk is written.
    pub boot: [u8; SECTOR_LENGTH],
    /// The disk's name, padded with spaces.
    pub label: Option<[u8; 11]>,
    /// The files, in directory order.
    pub files: Vec<File>,
    /// The names of folders found when reading. Their contents aren't read, and a disk
    /// with any can't be written.
    pub folders: Vec<[u8; 11]>,
}

impl Disk {
    /// An empty disk with a blank boot sector.
    #[must_use]
    pub const fn new(layout: Layout) -> Self {
        Self {
            layout,
            boot: [0; SECTOR_LENGTH],
            label: None,
            files: Vec::new(),
            folders: Vec::new(),
        }
    }

    /// Reads the files in the root directory.
    ///
    /// The image may stop early, as long as every file is all there.
    ///
    /// # Errors
    ///
    /// Any [`Error`] about an image: it isn't FAT12, or a file is damaged or missing.
    pub fn read(image: &[u8]) -> Result<Self, Error> {
        let layout = Layout::of(image)?;
        let table = image
            .get(layout.table_start()..layout.table_start() + layout.table_length())
            .ok_or(Error::TooShort)?;
        let directory = image
            .get(layout.directory_start()..layout.data_start())
            .ok_or(Error::TooShort)?;
        let mut disk = Self::new(layout);
        disk.boot.copy_from_slice(&image[..SECTOR_LENGTH]);
        disk.boot[DESCRIPTION].fill(0);
        let mut left = layout.capacity();
        for entry in directory.as_chunks::<ENTRY_LENGTH>().0 {
            match entry[0] {
                0 => break,
                DELETED => continue,
                _ => {}
            }
            let attributes = entry[11];
            if attributes & 0x3F == LONG_NAME {
                continue;
            }
            let mut name = [0; 11];
            name.copy_from_slice(&entry[..11]);
            if name[0] == ESCAPED {
                name[0] = DELETED;
            }
            if attributes & LABEL != 0 {
                disk.label.get_or_insert(name);
                continue;
            }
            if attributes & FOLDER != 0 {
                disk.folders.push(name);
                continue;
            }
            let length = u16_at(entry, 28) as usize | (u16_at(entry, 30) as usize) << 16;
            // Files can't share space, so together they never exceed the disk.
            left = left
                .checked_sub(length)
                .ok_or_else(|| Error::DamagedFile(full_name(&name)))?;
            let data = read_chain(image, table, &layout, u16_at(entry, 26), length)
                .ok_or_else(|| Error::DamagedFile(full_name(&name)))?;
            disk.files.push(File {
                name,
                attributes,
                time: u16_at(entry, 22),
                date: u16_at(entry, 24),
                data,
            });
        }
        Ok(disk)
    }

    /// Makes an image, with each file in one piece and in order.
    ///
    /// # Errors
    ///
    /// Any [`Error`] about writing: the files don't fit, or the directory can't hold them
    /// as described.
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        let layout = &self.layout;
        layout.check()?;
        if let Some(folder) = self.folders.first() {
            return Err(Error::Folder(full_name(folder)));
        }
        let entries = self.files.len() + usize::from(self.label.is_some());
        if entries > usize::from(layout.root_entries) {
            return Err(Error::TooManyFiles {
                files: entries,
                limit: layout.root_entries.into(),
            });
        }
        let mut image = vec![0; usize::from(layout.sectors) * SECTOR_LENGTH];
        image[..SECTOR_LENGTH].copy_from_slice(&self.boot);
        layout.describe(&mut image);

        let mut table = vec![0; layout.table_length()];
        set_link(&mut table, 0, 0xF00 | u16::from(layout.media));
        set_link(&mut table, 1, END_OF_FILE);
        let mut directory = Vec::with_capacity(entries * ENTRY_LENGTH);
        if let Some(label) = &self.label {
            add_entry(&mut directory, label, LABEL, [0; 4])?;
        }
        let cluster_length = layout.cluster_length();
        let mut next = 2;
        for (index, file) in self.files.iter().enumerate() {
            let name = || full_name(&file.name);
            if file.attributes & (LABEL | FOLDER) != 0 {
                return Err(Error::NotAFile(name()));
            }
            if self.files[..index].iter().any(|f| f.name == file.name) {
                return Err(Error::DuplicateName(name()));
            }
            let count = file.data.len().div_ceil(cluster_length);
            if next + count > layout.clusters() + 2 {
                return Err(Error::Full(name()));
            }
            let start = if count == 0 { 0 } else { next };
            for cluster in next..next + count {
                let link = if cluster + 1 == next + count {
                    END_OF_FILE
                } else {
                    cluster as u16 + 1
                };
                set_link(&mut table, cluster, link);
            }
            let at = layout.data_start() + (next - 2) * cluster_length;
            image[at..at + file.data.len()].copy_from_slice(&file.data);
            next += count;
            let length = file.data.len() as u32;
            add_entry(
                &mut directory,
                &file.name,
                file.attributes,
                [file.time, file.date, start as u16, length as u16],
            )?;
            let end = directory.len();
            directory[end - 2..].copy_from_slice(&((length >> 16) as u16).to_le_bytes());
        }
        for copy in 0..usize::from(layout.tables) {
            let at = layout.table_start() + copy * table.len();
            image[at..at + table.len()].copy_from_slice(&table);
        }
        let at = layout.directory_start();
        image[at..at + directory.len()].copy_from_slice(&directory);
        Ok(image)
    }
}

fn add_entry(
    directory: &mut Vec<u8>,
    name: &[u8; 11],
    attributes: u8,
    words: [u16; 4],
) -> Result<(), Error> {
    let mut stored = *name;
    match stored[0] {
        // These would end the directory, or read back as another letter.
        0 | ESCAPED => return Err(Error::BadName(full_name(name))),
        DELETED => stored[0] = ESCAPED,
        _ => {}
    }
    directory.extend(stored);
    directory.push(attributes);
    directory.extend([0; 10]);
    for word in words {
        directory.extend(word.to_le_bytes());
    }
    directory.extend([0; 2]);
    Ok(())
}

/// Follows a file through the table, reading only as many clusters as its length needs.
fn read_chain(
    image: &[u8],
    table: &[u8],
    layout: &Layout,
    first: u16,
    length: usize,
) -> Option<Vec<u8>> {
    let mut data = Vec::with_capacity(length);
    let mut cluster = usize::from(first);
    while data.len() < length {
        if !(2..layout.clusters() + 2).contains(&cluster) {
            return None;
        }
        let at = layout.data_start() + (cluster - 2) * layout.cluster_length();
        let count = layout.cluster_length().min(length - data.len());
        data.extend_from_slice(image.get(at..at + count)?);
        cluster = usize::from(link(table, cluster));
    }
    Some(data)
}

/// Links are 12 bits each, packed two to every three bytes.
fn link(table: &[u8], cluster: usize) -> u16 {
    let pair = u16_at(table, cluster * 3 / 2);
    if cluster.is_multiple_of(2) {
        pair & 0xFFF
    } else {
        pair >> 4
    }
}

fn set_link(table: &mut [u8], cluster: usize, link: u16) {
    let at = cluster * 3 / 2;
    let pair = u16_at(table, at);
    let pair = if cluster.is_multiple_of(2) {
        pair & 0xF000 | link
    } else {
        pair & 0x000F | link << 4
    };
    table[at..at + 2].copy_from_slice(&pair.to_le_bytes());
}

fn pack_name(name: &str) -> Option<[u8; 11]> {
    let (stem, extension) = name.split_once('.').unwrap_or((name, ""));
    let allowed =
        |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b"!#$%&'()-@^_`{}~".contains(&b);
    if stem.is_empty()
        || stem.len() > 8
        || extension.len() > 3
        || !stem.bytes().chain(extension.bytes()).all(allowed)
    {
        return None;
    }
    let mut packed = [b' '; 11];
    packed[..stem.len()].copy_from_slice(stem.as_bytes());
    packed[8..8 + extension.len()].copy_from_slice(extension.as_bytes());
    Some(packed)
}

/// Bytes outside ASCII depend on the machine's character set, so they show as `\x..`.
fn full_name(name: &[u8; 11]) -> String {
    let part = |bytes: &[u8]| bytes.trim_ascii_end().escape_ascii().to_string();
    let extension = part(&name[8..]);
    if extension.is_empty() {
        part(&name[..8])
    } else {
        format!("{}.{extension}", part(&name[..8]))
    }
}
