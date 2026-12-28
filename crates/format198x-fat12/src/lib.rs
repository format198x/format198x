//! FAT12 floppy disk images.
//!
//! MS-DOS, MSX and Atari ST floppies share this layout: a boot sector, one or more copies
//! of the file table, the root directory, then the files. [`Disk::read`] reads the files and
//! folders, and [`Disk::write`] makes an image from them.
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
//! [`Disk::boot`]. Long file names are ignored.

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
/// The lowest link that ends a file.
const LAST_LINK: u16 = 0xFF8;

/// The most folders that can sit one inside another.
pub const DEEPEST: usize = 32;
/// The two entries every folder starts with: itself, and the one it is in.
const THIS: [u8; 11] = *b".          ";
const PARENT: [u8; 11] = *b"..         ";

/// One file.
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

/// A folder and everything in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Eight letters of name and three of extension, padded with spaces.
    pub name: [u8; 11],
    /// Read-only is 1, hidden 2, system 4 and archive 32. The 16 that marks a folder is
    /// left out.
    pub attributes: u8,
    /// Hours, minutes and pairs of seconds, in 5, 6 and 5 bits.
    pub time: u16,
    /// Years since 1980, month and day, in 7, 4 and 5 bits.
    pub date: u16,
    /// The files, in directory order.
    pub files: Vec<File>,
    /// The folders inside this one, in directory order.
    pub folders: Vec<Folder>,
}

impl Folder {
    /// An empty folder with no attributes, dated 1 January 1980.
    ///
    /// # Errors
    ///
    /// [`Error::BadName`], as for [`File::new`].
    pub fn new(name: &str) -> Result<Self, Error> {
        Ok(Self {
            name: pack_name(name).ok_or_else(|| Error::BadName(name.to_owned()))?,
            attributes: 0,
            time: 0,
            date: 0x21,
            files: Vec::new(),
            folders: Vec::new(),
        })
    }

    /// The name as it is typed, such as `AUTO`.
    #[must_use]
    pub fn full_name(&self) -> String {
        full_name(&self.name)
    }
}

/// A disk's boot sector, label, files and folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    /// The disk's size and where its parts are.
    pub layout: Layout,
    /// The boot sector. Bytes 11 to 27 describe the layout, so they are zero here and
    /// filled in when the disk is written.
    pub boot: [u8; SECTOR_LENGTH],
    /// The disk's name, padded with spaces.
    pub label: Option<[u8; 11]>,
    /// The files outside any folder, in directory order.
    pub files: Vec<File>,
    /// The folders outside any other, in directory order.
    pub folders: Vec<Folder>,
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

    /// Reads the files and folders.
    ///
    /// The image may stop early, as long as every file is all there.
    ///
    /// # Errors
    ///
    /// Any [`Error`] about an image: it isn't FAT12, or a file or folder is damaged or
    /// missing.
    pub fn read(image: &[u8]) -> Result<Self, Error> {
        let layout = Layout::of(image)?;
        let table = image
            .get(layout.table_start()..layout.table_start() + layout.table_length())
            .ok_or(Error::TooShort)?;
        let directory = image
            .get(layout.directory_start()..layout.data_start())
            .ok_or(Error::TooShort)?;
        let mut boot = [0; SECTOR_LENGTH];
        boot.copy_from_slice(&image[..SECTOR_LENGTH]);
        boot[DESCRIPTION].fill(0);
        let mut reader = Reader {
            image,
            table,
            layout,
            left: layout.capacity(),
        };
        let found = reader.directory(directory, 0)?;
        Ok(Self {
            layout,
            boot,
            label: found.label,
            files: found.files,
            folders: found.folders,
        })
    }

    /// Makes an image, with each file and folder in one piece.
    ///
    /// A directory lists its files, then its folders, and what they hold follows on the disk
    /// in the same order.
    ///
    /// # Errors
    ///
    /// Any [`Error`] about writing: the files don't fit, or a directory can't hold them as
    /// described.
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        let layout = &self.layout;
        layout.check()?;
        let entries = self.files.len() + self.folders.len() + usize::from(self.label.is_some());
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
        let mut writer = Writer {
            image,
            table,
            layout,
            next: 2,
        };
        writer.contents(&mut directory, &self.files, &self.folders, 0, 0)?;
        let Writer {
            mut image, table, ..
        } = writer;
        for copy in 0..usize::from(layout.tables) {
            let at = layout.table_start() + copy * table.len();
            image[at..at + table.len()].copy_from_slice(&table);
        }
        let at = layout.directory_start();
        image[at..at + directory.len()].copy_from_slice(&directory);
        Ok(image)
    }
}

/// What a directory lists.
#[derive(Default)]
struct Contents {
    label: Option<[u8; 11]>,
    files: Vec<File>,
    folders: Vec<Folder>,
}

struct Reader<'a> {
    image: &'a [u8],
    table: &'a [u8],
    layout: Layout,
    /// Bytes no file or folder has claimed. Nothing can share space, so together they
    /// never exceed the disk, and a folder that leads back to itself runs out.
    left: usize,
}

impl Reader<'_> {
    /// Reads the entries of a directory `depth` folders down.
    fn directory(&mut self, entries: &[u8], depth: usize) -> Result<Contents, Error> {
        let mut found = Contents::default();
        for entry in entries.as_chunks::<ENTRY_LENGTH>().0 {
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
            if depth > 0 && is_link(&name) {
                continue;
            }
            if name[0] == ESCAPED {
                name[0] = DELETED;
            }
            if attributes & LABEL != 0 {
                found.label.get_or_insert(name);
                continue;
            }
            let (time, date) = (u16_at(entry, 22), u16_at(entry, 24));
            let first = usize::from(u16_at(entry, 26));
            if attributes & FOLDER != 0 {
                if depth == DEEPEST {
                    return Err(Error::TooDeep(full_name(&name)));
                }
                let inside = self
                    .folder(first)
                    .ok_or_else(|| Error::DamagedFile(full_name(&name)))?;
                let inside = self.directory(&inside, depth + 1)?;
                found.folders.push(Folder {
                    name,
                    attributes: attributes & !FOLDER,
                    time,
                    date,
                    files: inside.files,
                    folders: inside.folders,
                });
                continue;
            }
            let length = u16_at(entry, 28) as usize | (u16_at(entry, 30) as usize) << 16;
            let data = self
                .file(first, length)
                .ok_or_else(|| Error::DamagedFile(full_name(&name)))?;
            found.files.push(File {
                name,
                attributes,
                time,
                date,
                data,
            });
        }
        Ok(found)
    }

    /// Follows a file through the table, reading only as many clusters as its length needs.
    fn file(&mut self, mut cluster: usize, length: usize) -> Option<Vec<u8>> {
        self.left = self.left.checked_sub(length)?;
        let mut data = Vec::with_capacity(length);
        while data.len() < length {
            let count = self.layout.cluster_length().min(length - data.len());
            data.extend_from_slice(self.cluster(cluster)?.get(..count)?);
            cluster = usize::from(link(self.table, cluster));
        }
        Some(data)
    }

    /// Follows a folder through the table to its last entry or the end of its chain. It
    /// has no length of its own.
    fn folder(&mut self, mut cluster: usize) -> Option<Vec<u8>> {
        let mut entries = Vec::new();
        // Some disks use folders that lead nowhere as headings.
        while cluster != 0 && cluster < usize::from(LAST_LINK) {
            self.left = self.left.checked_sub(self.layout.cluster_length())?;
            let part = self.cluster(cluster)?;
            entries.extend_from_slice(part);
            if part.iter().step_by(ENTRY_LENGTH).any(|first| *first == 0) {
                break;
            }
            cluster = usize::from(link(self.table, cluster));
        }
        Some(entries)
    }

    /// What the image has of a cluster, if the disk has it at all.
    fn cluster(&self, cluster: usize) -> Option<&[u8]> {
        if !(2..self.layout.clusters() + 2).contains(&cluster) {
            return None;
        }
        let at = self.layout.data_start() + (cluster - 2) * self.layout.cluster_length();
        let end = (at + self.layout.cluster_length()).min(self.image.len());
        self.image.get(at..end)
    }
}

struct Writer<'a> {
    image: Vec<u8>,
    table: Vec<u8>,
    layout: &'a Layout,
    /// The first cluster not taken.
    next: usize,
}

impl Writer<'_> {
    /// Adds files and folders to `directory`, which starts at cluster `this` and is `depth`
    /// folders down, and puts what they hold on the disk.
    fn contents(
        &mut self,
        directory: &mut Vec<u8>,
        files: &[File],
        folders: &[Folder],
        this: usize,
        depth: usize,
    ) -> Result<(), Error> {
        let mut names = Vec::with_capacity(files.len() + folders.len());
        let mut check = |name: &[u8; 11], attributes: u8| {
            if attributes & (LABEL | FOLDER) != 0 {
                return Err(Error::NotAFile(full_name(name)));
            }
            if names.contains(name) {
                return Err(Error::DuplicateName(full_name(name)));
            }
            if depth > 0 && is_link(name) {
                return Err(Error::BadName(full_name(name)));
            }
            names.push(*name);
            Ok(())
        };
        for file in files {
            check(&file.name, file.attributes)?;
            let start = self.take(file.data.len(), &file.name)?;
            self.put(start, &file.data);
            let length = file.data.len() as u32;
            add_entry(
                directory,
                &file.name,
                file.attributes,
                [file.time, file.date, start as u16, length as u16],
            )?;
            let end = directory.len();
            directory[end - 2..].copy_from_slice(&((length >> 16) as u16).to_le_bytes());
        }
        for folder in folders {
            check(&folder.name, folder.attributes)?;
            if depth == DEEPEST {
                return Err(Error::TooDeep(folder.full_name()));
            }
            let entries = 2 + folder.files.len() + folder.folders.len();
            let start = self.take(entries * ENTRY_LENGTH, &folder.name)?;
            let stamp = |cluster: usize| [folder.time, folder.date, cluster as u16, 0];
            let mut inside = Vec::with_capacity(entries * ENTRY_LENGTH);
            add_entry(&mut inside, &THIS, FOLDER, stamp(start))?;
            add_entry(&mut inside, &PARENT, FOLDER, stamp(this))?;
            self.contents(
                &mut inside,
                &folder.files,
                &folder.folders,
                start,
                depth + 1,
            )?;
            self.put(start, &inside);
            add_entry(
                directory,
                &folder.name,
                folder.attributes | FOLDER,
                stamp(start),
            )?;
        }
        Ok(())
    }

    /// Links up the clusters `length` bytes need, and gives the first: 0 for none.
    fn take(&mut self, length: usize, name: &[u8; 11]) -> Result<usize, Error> {
        let count = length.div_ceil(self.layout.cluster_length());
        let end = self.next + count;
        if end > self.layout.clusters() + 2 {
            return Err(Error::Full(full_name(name)));
        }
        let start = if count == 0 { 0 } else { self.next };
        for cluster in self.next..end {
            let link = if cluster + 1 == end {
                END_OF_FILE
            } else {
                cluster as u16 + 1
            };
            set_link(&mut self.table, cluster, link);
        }
        self.next = end;
        Ok(start)
    }

    fn put(&mut self, start: usize, data: &[u8]) {
        if !data.is_empty() {
            let at = self.layout.data_start() + (start - 2) * self.layout.cluster_length();
            self.image[at..at + data.len()].copy_from_slice(data);
        }
    }
}

/// Whether this is one of the two entries every folder starts with.
fn is_link(name: &[u8; 11]) -> bool {
    [THIS, PARENT].contains(name)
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
