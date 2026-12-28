use std::ops::Range;

use crate::{Error, LAST_CLUSTER, SECTOR_LENGTH};

/// The bytes of the boot sector that describe the layout.
pub(crate) const DESCRIPTION: Range<usize> = 11..28;

/// A disk's size and where its parts are.
///
/// The constants are the eight floppy formats of MS-DOS 2 and 3.2, which MSX-DOS shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Sectors on the whole disk.
    pub sectors: u16,
    /// Sectors in a cluster, the smallest space a file can take. A power of two.
    pub sectors_per_cluster: u8,
    /// Sectors before the first file table, counting the boot sector.
    pub reserved_sectors: u16,
    /// Copies of the file table, usually two.
    pub tables: u8,
    /// Sectors in each copy of the file table.
    pub sectors_per_table: u16,
    /// The most files, folders and labels the root directory can hold.
    pub root_entries: u16,
    /// The byte that stands for the format, `$F0` or `$F8` to `$FF`. Some Atari ST disks
    /// have 0.
    pub media: u8,
    /// Sectors on each track.
    pub sectors_per_track: u16,
    /// Sides of the disk used.
    pub sides: u16,
}

const fn floppy(media: u8, sectors: u16, track: u16, sides: u16, table: u16) -> Layout {
    let small = matches!(media, 0xFC | 0xFE);
    Layout {
        sectors,
        sectors_per_cluster: if small { 1 } else { 2 },
        reserved_sectors: 1,
        tables: 2,
        sectors_per_table: table,
        root_entries: if small { 64 } else { 112 },
        media,
        sectors_per_track: track,
        sides,
    }
}

impl Layout {
    /// 80 tracks of 9 sectors on one side: the smaller 3.5-inch disk, and the size every
    /// MSX 3.5-inch drive can read.
    pub const SINGLE_SIDED_360K: Self = floppy(0xF8, 720, 9, 1, 2);
    /// 80 tracks of 9 sectors on two sides: the usual 3.5-inch disk.
    pub const DOUBLE_SIDED_720K: Self = floppy(0xF9, 1440, 9, 2, 3);
    /// 80 tracks of 8 sectors on one side.
    pub const SINGLE_SIDED_320K: Self = floppy(0xFA, 640, 8, 1, 1);
    /// 80 tracks of 8 sectors on two sides.
    pub const DOUBLE_SIDED_640K: Self = floppy(0xFB, 1280, 8, 2, 2);
    /// 40 tracks of 9 sectors on one side.
    pub const SINGLE_SIDED_180K: Self = floppy(0xFC, 360, 9, 1, 2);
    /// 40 tracks of 9 sectors on two sides: the usual 5.25-inch disk.
    pub const DOUBLE_SIDED_360K: Self = floppy(0xFD, 720, 9, 2, 2);
    /// 40 tracks of 8 sectors on one side.
    pub const SINGLE_SIDED_160K: Self = floppy(0xFE, 320, 8, 1, 1);
    /// 40 tracks of 8 sectors on two sides.
    pub const DOUBLE_SIDED_320K: Self = floppy(0xFF, 640, 8, 2, 1);

    const FLOPPIES: [Self; 8] = [
        Self::SINGLE_SIDED_360K,
        Self::DOUBLE_SIDED_720K,
        Self::SINGLE_SIDED_320K,
        Self::DOUBLE_SIDED_640K,
        Self::SINGLE_SIDED_180K,
        Self::DOUBLE_SIDED_360K,
        Self::SINGLE_SIDED_160K,
        Self::DOUBLE_SIDED_320K,
    ];

    /// The layout of an image: from its boot sector, or from the first byte of its file
    /// table when the boot sector doesn't describe one, as on the earliest disks.
    ///
    /// # Errors
    ///
    /// [`Error::TooShort`] or [`Error::NotFat12`].
    pub fn of(image: &[u8]) -> Result<Self, Error> {
        if image.len() < SECTOR_LENGTH * 2 {
            return Err(Error::TooShort);
        }
        let described = Self {
            sectors: u16_at(image, 19),
            sectors_per_cluster: image[13],
            // Some Atari ST formatters leave these two as zero, meaning the usual.
            reserved_sectors: u16_at(image, 14).max(1),
            tables: match image[16] {
                0 => 2,
                tables => tables,
            },
            sectors_per_table: u16_at(image, 22),
            root_entries: u16_at(image, 17),
            media: image[21],
            sectors_per_track: u16_at(image, 24),
            sides: u16_at(image, 26),
        };
        if usize::from(u16_at(image, 11)) == SECTOR_LENGTH && described.check().is_ok() {
            return Ok(described);
        }
        let table = &image[SECTOR_LENGTH..];
        Self::FLOPPIES
            .into_iter()
            .find(|f| table[..3] == [f.media, 0xFF, 0xFF])
            .ok_or(Error::NotFat12)
    }

    /// Bytes of files the disk can hold, when they fill their clusters.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.clusters() * self.cluster_length()
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        let sound = self.sectors_per_cluster.is_power_of_two()
            && self.reserved_sectors > 0
            && self.tables > 0
            && self.sectors_per_table > 0
            && self.root_entries > 0
            && usize::from(self.sectors) * SECTOR_LENGTH
                >= self.data_start() + self.cluster_length()
            // More clusters than this means 16-bit links.
            && self.data_clusters() < 4085;
        if sound { Ok(()) } else { Err(Error::NotFat12) }
    }

    /// Writes the layout into a boot sector.
    pub(crate) fn describe(&self, boot: &mut [u8]) {
        let mut put = |at: usize, word: u16| {
            boot[at..at + 2].copy_from_slice(&word.to_le_bytes());
        };
        put(11, SECTOR_LENGTH as u16);
        put(14, self.reserved_sectors);
        put(17, self.root_entries);
        put(19, self.sectors);
        put(22, self.sectors_per_table);
        put(24, self.sectors_per_track);
        put(26, self.sides);
        boot[13] = self.sectors_per_cluster;
        boot[16] = self.tables;
        boot[21] = self.media;
    }

    pub(crate) fn cluster_length(&self) -> usize {
        usize::from(self.sectors_per_cluster) * SECTOR_LENGTH
    }

    pub(crate) fn table_start(&self) -> usize {
        usize::from(self.reserved_sectors) * SECTOR_LENGTH
    }

    pub(crate) fn table_length(&self) -> usize {
        usize::from(self.sectors_per_table) * SECTOR_LENGTH
    }

    pub(crate) fn directory_start(&self) -> usize {
        self.table_start() + usize::from(self.tables) * self.table_length()
    }

    pub(crate) fn data_start(&self) -> usize {
        self.directory_start()
            + (usize::from(self.root_entries) * 32).next_multiple_of(SECTOR_LENGTH)
    }

    fn data_clusters(&self) -> usize {
        (usize::from(self.sectors) * SECTOR_LENGTH).saturating_sub(self.data_start())
            / self.cluster_length()
    }

    /// The clusters that exist and that the table has room to link.
    pub(crate) fn clusters(&self) -> usize {
        self.data_clusters()
            .min(self.table_length() * 2 / 3 - 2)
            .min(LAST_CLUSTER - 1)
    }
}

pub(crate) fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}
