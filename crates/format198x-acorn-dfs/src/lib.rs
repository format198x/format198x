//! Acorn DFS discs, as the BBC Micro's disc filing system reads and writes
//! them.
//!
//! A side is 40 or 80 tracks of ten 256-byte sectors. Its first two sectors
//! are the catalogue; files follow, each in one unbroken run of sectors. An
//! `.ssd` image is one side's sectors in order. A `.dsd` image is two sides,
//! a track from each in turn.
//!
//! The layout is in Colin Pharo's *The Advanced Disk User Guide for the BBC
//! Microcomputer*, sections 4.1.1 and 4.1.2, and in the *New Advanced User
//! Guide* (1987), section 16.3.3. The order of files in the catalogue is what
//! Acorn's DFS ROM wrote in MAME; that disc is this crate's test fixture.

#![warn(missing_docs)]

use core::fmt;

/// Bytes in a sector.
pub const SECTOR_LENGTH: usize = 256;
/// Sectors in a track.
pub const SECTORS_PER_TRACK: usize = 10;
/// The most files a side can hold.
pub const MOST_FILES: usize = 31;
/// The longest file name, not counting its directory.
pub const NAME_LENGTH: usize = 7;
/// The longest title.
pub const TITLE_LENGTH: usize = 12;
/// Sectors on a 40-track side.
pub const FORTY_TRACKS: u16 = 400;
/// Sectors on an 80-track side.
pub const EIGHTY_TRACKS: u16 = 800;

/// The catalogue's sectors, which files come after.
const CATALOGUE_SECTORS: usize = 2;
const TRACK_LENGTH: usize = SECTOR_LENGTH * SECTORS_PER_TRACK;
/// The most sectors the catalogue's ten bits can count.
const MOST_SECTORS: u16 = 1023;

/// What happens to the file `$.!BOOT` when SHIFT and BREAK are pressed, as
/// `*OPT 4` sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Boot {
    /// Nothing (`*OPT 4,0`).
    #[default]
    Off,
    /// `*LOAD` it (`*OPT 4,1`).
    Load,
    /// `*RUN` it (`*OPT 4,2`).
    Run,
    /// `*EXEC` it: read it as if typed (`*OPT 4,3`).
    Exec,
}

/// A file on a disc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The one-character directory, usually `$`.
    pub directory: u8,
    /// The name: one to seven characters, not ending in a space. The DFS
    /// reads `#`, `*`, `.` and `:` in a command as something other than a
    /// name, but discs do hold files whose names have them.
    pub name: Vec<u8>,
    /// Where `*LOAD` puts it. `$FFFF` in the top half means the BBC Micro's
    /// own memory; otherwise it is a second processor's.
    pub load_address: u32,
    /// Where `*RUN` starts it, in the same form.
    pub execution_address: u32,
    /// Whether it is locked against being changed or deleted.
    pub locked: bool,
    /// The contents.
    pub data: Vec<u8>,
}

/// One side of a disc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// The title, up to 12 characters, without the spaces or zeros that pad
    /// it. Some discs put teletext control codes here to colour it.
    pub title: Vec<u8>,
    /// How many times the catalogue has been written, in binary-coded
    /// decimal.
    pub cycle: u8,
    /// What SHIFT and BREAK do.
    pub boot: Boot,
    /// The side's size: [`FORTY_TRACKS`] or [`EIGHTY_TRACKS`]. Some images
    /// give another number, from 2 to 1023.
    pub sectors: u16,
    /// The files, in the order they lie on the disc.
    pub files: Vec<File>,
}

/// Why a disc could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The image is too short for a catalogue.
    TooShort(usize),
    /// The catalogue's file count is not one a DFS writes.
    BadCount(u8),
    /// A side can't have this many sectors.
    BadSize(u16),
    /// A file lies in the catalogue, or past the end of the side or image.
    BadPlace {
        /// The file, as `D.NAME`.
        file: String,
        /// Its first sector.
        sector: u16,
        /// Its length in bytes.
        length: u32,
    },
    /// The title is over 12 characters.
    LongTitle(String),
    /// A name the catalogue can't hold: empty, over seven characters, or
    /// ending in a space; or a directory outside ASCII.
    BadName(String),
    /// Two files have the same name. The DFS ignores case.
    SameName(String),
    /// An address the catalogue's 18 bits can't hold.
    BadAddress(u32),
    /// More than 31 files.
    TooManyFiles(usize),
    /// The files need more sectors than the side has.
    Full {
        /// Sectors needed, with the catalogue.
        needed: usize,
        /// Sectors on the side.
        sectors: u16,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort(n) => write!(f, "{n} bytes is too short for a DFS catalogue"),
            Self::BadCount(n) => write!(f, "{n:#04x} is not a DFS file count"),
            Self::BadSize(n) => write!(f, "a DFS side can't have {n} sectors"),
            Self::BadPlace {
                file,
                sector,
                length,
            } => write!(
                f,
                "{file} ({length} bytes from sector {sector}) is not all on the disc"
            ),
            Self::LongTitle(t) => {
                write!(f, "title \"{t}\" is over {TITLE_LENGTH} characters")
            }
            Self::BadName(n) => write!(
                f,
                "{n} is not a directory and a name of 1 to {NAME_LENGTH} characters"
            ),
            Self::SameName(n) => write!(f, "two files are called {n}"),
            Self::BadAddress(a) => write!(f, "address {a:#x} does not fit a DFS catalogue"),
            Self::TooManyFiles(n) => write!(f, "{n} files; a side holds {MOST_FILES}"),
            Self::Full { needed, sectors } => {
                write!(f, "the files need {needed} sectors; the side has {sectors}")
            }
        }
    }
}

impl core::error::Error for Error {}

impl File {
    /// The name with its directory, as in `$.!BOOT`.
    #[must_use]
    pub fn full_name(&self) -> String {
        format!(
            "{}.{}",
            self.directory.escape_ascii(),
            self.name.escape_ascii()
        )
    }
}

impl Side {
    /// An empty side of `sectors` sectors.
    #[must_use]
    pub const fn new(sectors: u16) -> Self {
        Self {
            title: Vec::new(),
            cycle: 0,
            boot: Boot::Off,
            sectors,
            files: Vec::new(),
        }
    }

    /// Read a side from its sectors. The image may stop after the last file.
    ///
    /// # Errors
    ///
    /// Returns an error when the image holds no DFS catalogue, or a file's
    /// contents are not all there.
    pub fn read(image: &[u8]) -> Result<Self, Error> {
        let Some((names, rest)) = image.split_first_chunk::<SECTOR_LENGTH>() else {
            return Err(Error::TooShort(image.len()));
        };
        let Some(places) = rest.first_chunk::<SECTOR_LENGTH>() else {
            return Err(Error::TooShort(image.len()));
        };
        let count = places[5];
        if count % 8 != 0 {
            return Err(Error::BadCount(count));
        }
        let sectors = u16::from_be_bytes([places[6] & 3, places[7]]);
        check_size(sectors)?;

        let mut title = [&names[..8], &places[..4]].concat();
        let end = title.iter().rposition(|b| !matches!(b, 0 | b' '));
        title.truncate(end.map_or(0, |i| i + 1));

        let mut files = Vec::with_capacity(usize::from(count / 8));
        // The catalogue lists the last file on the disc first.
        for at in (1..=usize::from(count / 8)).rev().map(|entry| entry * 8) {
            let (name, place) = (&names[at..at + 8], &places[at..at + 8]);
            let word = |i: usize| u32::from(u16::from_le_bytes([place[i], place[i + 1]]));
            let high = |shift: u8| u32::from(place[6] >> shift & 3) << 16;
            let length = word(4) | high(4);
            let sector = u16::from_be_bytes([place[6] & 3, place[7]]);
            let used = name[..NAME_LENGTH].iter().rposition(|b| *b != b' ');
            let mut file = File {
                directory: name[7] & 0x7f,
                name: name[..used.map_or(0, |i| i + 1)].to_vec(),
                load_address: widen(word(0) | high(2)),
                execution_address: widen(word(2) | high(6)),
                locked: name[7] & 0x80 != 0,
                data: Vec::new(),
            };
            let start = usize::from(sector) * SECTOR_LENGTH;
            let end = start + length as usize;
            let on_disc = usize::from(sector) >= CATALOGUE_SECTORS
                && end <= usize::from(sectors) * SECTOR_LENGTH;
            match image.get(start..end) {
                // An empty file's sector means nothing.
                _ if length == 0 => {}
                Some(data) if on_disc => file.data = data.to_vec(),
                _ => {
                    return Err(Error::BadPlace {
                        file: file.full_name(),
                        sector,
                        length,
                    });
                }
            }
            files.push((sector, file));
        }
        files.sort_by_key(|(sector, _)| *sector);
        Ok(Self {
            title,
            cycle: places[4],
            boot: match places[6] >> 4 & 3 {
                0 => Boot::Off,
                1 => Boot::Load,
                2 => Boot::Run,
                _ => Boot::Exec,
            },
            sectors,
            files: files.into_iter().map(|(_, file)| file).collect(),
        })
    }

    /// The side's sectors, at full size: an `.ssd` image. Files follow the
    /// catalogue in order, with no gaps.
    ///
    /// # Errors
    ///
    /// Returns an error when a name, title or address doesn't fit the
    /// catalogue, or the files don't fit the side.
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        check_size(self.sectors)?;
        if self.title.len() > TITLE_LENGTH {
            return Err(Error::LongTitle(self.title.escape_ascii().to_string()));
        }
        if self.files.len() > MOST_FILES {
            return Err(Error::TooManyFiles(self.files.len()));
        }
        for (i, file) in self.files.iter().enumerate() {
            if !(1..=NAME_LENGTH).contains(&file.name.len())
                || file.name.ends_with(b" ")
                || !file.directory.is_ascii()
            {
                return Err(Error::BadName(file.full_name()));
            }
            let same = |other: &File| {
                other.directory.eq_ignore_ascii_case(&file.directory)
                    && other.name.eq_ignore_ascii_case(&file.name)
            };
            if self.files[..i].iter().any(same) {
                return Err(Error::SameName(file.full_name()));
            }
        }
        let needed = CATALOGUE_SECTORS
            + (self.files.iter())
                .map(|f| f.data.len().div_ceil(SECTOR_LENGTH))
                .sum::<usize>();
        if needed > usize::from(self.sectors) {
            return Err(Error::Full {
                needed,
                sectors: self.sectors,
            });
        }

        let mut image = vec![0; usize::from(self.sectors) * SECTOR_LENGTH];
        let mut title = [0; TITLE_LENGTH];
        title[..self.title.len()].copy_from_slice(&self.title);
        image[..8].copy_from_slice(&title[..8]);
        let places = SECTOR_LENGTH;
        image[places..places + 4].copy_from_slice(&title[8..]);
        let boot = match self.boot {
            Boot::Off => 0,
            Boot::Load => 1,
            Boot::Run => 2,
            Boot::Exec => 3,
        };
        let [size_high, size_low] = self.sectors.to_be_bytes();
        // At most 31 files, so the count fits.
        let count = (self.files.len() * 8) as u8;
        image[places + 4..places + 8].copy_from_slice(&[
            self.cycle,
            count,
            boot << 4 | size_high,
            size_low,
        ]);

        let mut sector = CATALOGUE_SECTORS;
        for (file, at) in self.files.iter().zip((1..=self.files.len()).rev()) {
            let (load, load_high) = narrow(file.load_address)?;
            let (execution, execution_high) = narrow(file.execution_address)?;
            // The files fit the side, so both of these fit 18 and 10 bits.
            let [_, length_high, l1, l0] = (file.data.len() as u32).to_be_bytes();
            let [sector_high, sector_low] = (sector as u16).to_be_bytes();

            let mut name = [b' '; 8];
            name[..file.name.len()].copy_from_slice(&file.name);
            name[7] = file.directory | if file.locked { 0x80 } else { 0 };
            image[at * 8..at * 8 + 8].copy_from_slice(&name);
            let place = places + at * 8;
            image[place..place + 2].copy_from_slice(&load);
            image[place + 2..place + 4].copy_from_slice(&execution);
            image[place + 4..place + 8].copy_from_slice(&[
                l0,
                l1,
                execution_high << 6 | length_high << 4 | load_high << 2 | sector_high,
                sector_low,
            ]);

            let start = sector * SECTOR_LENGTH;
            image[start..start + file.data.len()].copy_from_slice(&file.data);
            sector += file.data.len().div_ceil(SECTOR_LENGTH);
        }
        Ok(image)
    }
}

/// The two sides of a `.dsd` image, each as an `.ssd` image. The image may be
/// cut short, which cuts the sides short too.
#[must_use]
pub fn split_sides(dsd: &[u8]) -> [Vec<u8>; 2] {
    let mut sides = [Vec::new(), Vec::new()];
    for (track, data) in dsd.chunks(TRACK_LENGTH).enumerate() {
        sides[track % 2].extend_from_slice(data);
    }
    sides
}

/// One `.dsd` image from two `.ssd` images. The shorter is filled out with
/// zeros, and both are filled to a whole track.
#[must_use]
pub fn join_sides(first: &[u8], second: &[u8]) -> Vec<u8> {
    let tracks = first.len().max(second.len()).div_ceil(TRACK_LENGTH);
    let mut dsd = vec![0; tracks * 2 * TRACK_LENGTH];
    for (side, image) in [first, second].into_iter().enumerate() {
        for (track, data) in image.chunks(TRACK_LENGTH).enumerate() {
            let at = (track * 2 + side) * TRACK_LENGTH;
            dsd[at..at + data.len()].copy_from_slice(data);
        }
    }
    dsd
}

fn check_size(sectors: u16) -> Result<(), Error> {
    if usize::from(sectors) < CATALOGUE_SECTORS || sectors > MOST_SECTORS {
        return Err(Error::BadSize(sectors));
    }
    Ok(())
}

/// An 18-bit address as the BBC Micro prints it: both top bits set means the
/// machine's own memory, `$FFFF` in the top half.
const fn widen(address: u32) -> u32 {
    if address >> 16 == 3 {
        address | 0xffff_0000
    } else {
        address
    }
}

/// An address's low 16 bits, low byte first, and its top two.
fn narrow(address: u32) -> Result<([u8; 2], u8), Error> {
    let [high, middle, l1, l0] = address.to_be_bytes();
    match (high, middle) {
        (0xff, 0xff) => Ok(([l0, l1], 3)),
        (0, 0..=2) => Ok(([l0, l1], middle)),
        _ => Err(Error::BadAddress(address)),
    }
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
