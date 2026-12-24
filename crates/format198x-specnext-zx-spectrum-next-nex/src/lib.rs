//! ZX Spectrum Next `.nex` programs: read and write.
//!
//! A 512-byte header, then the blocks it lists. Words are stored low byte
//! first.
//!
//! ```text
//! offset  size  field
//! 0       8     "Next", then the version: "V1.0" to "V1.3"
//! 8       1     RAM needed: 0 for 768K, 1 for 1792K
//! 9       1     number of banks in the file
//! 10      1     loading screens in the file, one bit each
//! 11      1     border colour
//! 12      4     SP, PC
//! 16      2     number of extra files
//! 18      112   for each bank, not 0 if it is in the file
//! 130     4     loading bar: on, colour, delay per bank, delay at the start
//! 134     1     1 to keep the Next registers as they are
//! 135     3     core version needed
//! 138     1     Timex hi-res colour, or a large Layer 2 screen's palette offset
//! 139     1     bank to page in at $C000
//! 140     2     what to do with the file's handle
//! 142     1     1 to leave the expansion bus on
//! 143     1     1 if there is a checksum            (V1.3)
//! 144     4     offset of the first bank            (V1.3)
//! 148     4     command line buffer: address, size  (V1.3)
//! 152     1     large or tilemap loading screen     (V1.3)
//! 153     1     1 if there is copper code           (V1.3)
//! 154     4     tilemap registers                   (V1.3)
//! 158     1     loading bar's Y position            (V1.3)
//! 159     349   unused
//! 508     4     CRC-32C of the file                 (V1.3)
//! ```
//!
//! The blocks follow in this order: palette, Layer 2, ULA, LoRes, Timex
//! hi-res, Timex hi-colour, large Layer 2, copper, and the banks in the order
//! [`bank_order`] gives. Anything after them belongs to the program.
//!
//! Sources: Jim Bagley's `.nexload` v18 (2024), the loader's source in the ZX
//! Spectrum Next distribution, for the header to offset 142 and the blocks of
//! V1.0 to V1.2; and the SpecNext Wiki's "NEX file format" and "Alternative
//! NEX file formats" pages, for the order of the banks and all of V1.3.

#![warn(missing_docs)]

use core::fmt;
use std::collections::BTreeMap;

mod crc;

/// Bytes in the header.
pub const HEADER_LEN: usize = 512;
/// Bytes in a bank.
pub const BANK_LEN: usize = 0x4000;
/// Banks a Next can have.
pub const BANKS: u8 = 112;
/// Bytes in a palette: 256 colours of two bytes each.
pub const PALETTE_LEN: usize = 512;
/// Bytes in a 256x192 Layer 2 screen.
pub const LAYER2_LEN: usize = 0xC000;
/// Bytes in a ULA screen.
pub const ULA_LEN: usize = 0x1B00;
/// Bytes in a LoRes, Timex hi-res or Timex hi-colour screen.
pub const DOUBLE_LEN: usize = 0x3000;
/// Bytes in a 320x256 or 640x256 Layer 2 screen.
pub const LARGE_LEN: usize = 0x1_4000;
/// Bytes of copper code.
pub const COPPER_LEN: usize = 0x800;

const MAGIC: &[u8; 4] = b"Next";
const LAYER2: u8 = 1;
const ULA: u8 = 2;
const LORES: u8 = 4;
const HIRES: u8 = 8;
const HICOLOUR: u8 = 16;
const LARGE: u8 = 64;
const NO_PALETTE: u8 = 128;

/// A file's version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Version {
    /// V1.0.
    V1_0,
    /// V1.1.
    V1_1,
    /// V1.2, the latest the Next's own loader documents.
    #[default]
    V1_2,
    /// V1.3, an unofficial extension.
    V1_3,
}

/// The loading screens in a file. It normally has one at most.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Screens {
    /// A 256x192 Layer 2 screen, [`LAYER2_LEN`] bytes.
    pub layer2: Option<Vec<u8>>,
    /// A ULA screen, [`ULA_LEN`] bytes.
    pub ula: Option<Vec<u8>>,
    /// A LoRes screen, [`DOUBLE_LEN`] bytes.
    pub lores: Option<Vec<u8>>,
    /// A Timex hi-res screen, [`DOUBLE_LEN`] bytes.
    pub hires: Option<Vec<u8>>,
    /// A Timex hi-colour screen, [`DOUBLE_LEN`] bytes.
    pub hicolour: Option<Vec<u8>>,
}

/// A loading screen only V1.3 has. It cannot be mixed with [`Screens`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LargeScreen {
    /// 320x256 in 256 colours, [`LARGE_LEN`] bytes in columns.
    Layer2x320(Vec<u8>),
    /// 640x256 in 16 colours, [`LARGE_LEN`] bytes in columns.
    Layer2x640(Vec<u8>),
    /// A tilemap. Its data is in bank 5, so it has no block of its own.
    Tilemap,
}

/// A V1.3 file's checksum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Checksum {
    /// The file has none.
    #[default]
    None,
    /// The file has the right one, which [`Nex::encode`] works out.
    Correct,
    /// The file has this one, which is not what [`checksum`] gives. SjASMPlus
    /// 1.24.0 writes such files: it takes the header as it was when the file
    /// was opened, not as it ends up.
    Other(u32),
}

/// What V1.3 adds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extended {
    /// The checksum.
    pub checksum: Checksum,
    /// Where the loader copies the command line, or 0 for nowhere.
    pub command_line: u16,
    /// The size of the buffer there.
    pub command_line_len: u16,
    /// The loading screen, if it is one only V1.3 has.
    pub screen: Option<LargeScreen>,
    /// Copper code to run while the file loads, [`COPPER_LEN`] bytes.
    pub copper: Option<Vec<u8>>,
    /// The Next registers `$6B`, `$6C`, `$6E` and `$6F` for a tilemap screen.
    pub tilemap: [u8; 4],
    /// The loading bar's Y position on a large Layer 2 screen.
    pub loading_bar_y: u8,
}

/// A `.nex` program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nex {
    /// The file's version.
    pub version: Version,
    /// The RAM needed: 0 for 768K, 1 for 1792K.
    pub ram_required: u8,
    /// The border colour, 0 to 7.
    pub border: u8,
    /// The stack pointer.
    pub sp: u16,
    /// Where the program starts, or 0 to load it and not run it.
    pub pc: u16,
    /// A number of extra files, which nothing is known to use.
    pub extra_files: u16,
    /// 1 to draw a loading bar.
    pub loading_bar: u8,
    /// The loading bar's colour.
    pub loading_bar_colour: u8,
    /// Frames to wait after each bank.
    pub bank_delay: u8,
    /// Frames to wait before the program starts.
    pub start_delay: u8,
    /// 1 to keep the Next registers, 0 to reset them.
    pub preserve_next_registers: u8,
    /// The core version needed: major, minor, subminor.
    pub core: [u8; 3],
    /// The Timex hi-res colour, in bits 3 to 5. On a large Layer 2 screen it
    /// is the palette offset instead.
    pub hires_colour: u8,
    /// The bank paged in at `$C000` before the program starts.
    pub entry_bank: u8,
    /// 0 to close the file. Below `$4000`, the loader leaves it open and
    /// passes its handle in BC; from there up, it writes the handle to this
    /// address.
    pub file_handle: u16,
    /// 1 to leave the expansion bus as it is, 0 to turn it off.
    pub preserve_expansion_bus: u8,
    /// The header's "no palette" flag. A Layer 2, LoRes or
    /// [large](LargeScreen) screen without a palette must have it.
    pub no_palette: bool,
    /// The loading screen's palette, [`PALETTE_LEN`] bytes. Only a Layer 2,
    /// LoRes or [large](LargeScreen) screen has one.
    pub palette: Option<Vec<u8>>,
    /// The loading screen.
    pub screens: Screens,
    /// The banks by number, below [`BANKS`], of [`BANK_LEN`] bytes each.
    pub banks: BTreeMap<u8, Vec<u8>>,
    /// The header's number of banks, if it is not how many the file has. The
    /// loader does not read it, and some files have it wrong.
    pub bank_count: Option<u8>,
    /// What the header holds for each bank in the file: 1, or 255 from some
    /// early tools. The loader takes anything but 0.
    pub bank_flag: u8,
    /// What V1.3 adds. An earlier version has only the default.
    pub extended: Extended,
    /// What follows the last bank, for the program to read itself.
    pub trailing: Vec<u8>,
}

impl Default for Nex {
    /// An empty V1.2 file that needs no core in particular.
    fn default() -> Self {
        Self {
            version: Version::default(),
            ram_required: 0,
            border: 0,
            sp: 0,
            pc: 0,
            extra_files: 0,
            loading_bar: 0,
            loading_bar_colour: 0,
            bank_delay: 0,
            start_delay: 0,
            preserve_next_registers: 0,
            core: [0; 3],
            hires_colour: 0,
            entry_bank: 0,
            file_handle: 0,
            preserve_expansion_bus: 0,
            no_palette: false,
            palette: None,
            screens: Screens::default(),
            banks: BTreeMap::new(),
            bank_count: None,
            bank_flag: 1,
            extended: Extended::default(),
            trailing: Vec::new(),
        }
    }
}

/// Why a file could not be read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The file does not start with `Next`.
    NotNex,
    /// The file is shorter than its header, or than its header says.
    TooShort {
        /// Bytes present.
        len: usize,
        /// Bytes needed.
        expected: usize,
    },
    /// The version is not V1.0 to V1.3.
    UnsupportedVersion([u8; 4]),
    /// The loading screen's flags are not ones the version has.
    UnsupportedScreen {
        /// The flags at offset 10.
        flags: u8,
        /// The V1.3 screen at offset 152.
        large: u8,
    },
    /// A byte that must be 0 or 1 is neither, or a bank's flag is not the
    /// same as the others.
    BadFlag {
        /// Its offset in the header.
        offset: usize,
        /// Its value.
        value: u8,
    },
    /// The first bank is not where a V1.3 header says.
    BanksOffset {
        /// Where the header says.
        offset: u32,
        /// Where it is.
        expected: u32,
    },
    /// A byte of the header that the version does not use is not 0.
    Unused {
        /// Its offset.
        offset: usize,
    },
    /// On encode: a block is the wrong length.
    BadLength {
        /// Which block.
        block: &'static str,
        /// Bytes supplied.
        len: usize,
        /// Bytes needed.
        expected: usize,
    },
    /// On encode: a bank's number is not below [`BANKS`].
    BankNumber(u8),
    /// On encode: the flag for the banks in the file is 0.
    BankFlag,
    /// On encode: the palette and the "no palette" flag do not agree with
    /// each other or with the loading screen.
    Palette,
    /// On encode: the file uses what only V1.3 has.
    NeedsV1_3,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotNex => write!(f, "this is not a NEX file: no \"Next\" marker"),
            Self::TooShort { len, expected } => {
                write!(f, "NEX file too short: {len} bytes (need {expected})")
            }
            Self::UnsupportedVersion(version) => write!(
                f,
                "NEX version \"{}\" is not supported, only V1.0 to V1.3",
                version.escape_ascii()
            ),
            Self::UnsupportedScreen { flags, large } => write!(
                f,
                "loading screen flags ${flags:02X} and ${large:02X} are not supported"
            ),
            Self::BadFlag { offset, value } => {
                write!(f, "header byte {offset} cannot be {value}")
            }
            Self::BanksOffset { offset, expected } => {
                write!(f, "header has the first bank at {offset}, not {expected}")
            }
            Self::Unused { offset } => {
                write!(
                    f,
                    "header byte {offset} is unused in this version, but not 0"
                )
            }
            Self::BadLength {
                block,
                len,
                expected,
            } => write!(f, "{block} is {len} bytes; it must be {expected}"),
            Self::BankNumber(bank) => write!(f, "bank {bank} is not in 0 to 111"),
            Self::BankFlag => write!(f, "the flag for a bank in the file cannot be 0"),
            Self::Palette => write!(
                f,
                "a Layer 2 or LoRes loading screen needs a palette or the \"no palette\" flag, \
                 and no other screen can have a palette"
            ),
            Self::NeedsV1_3 => write!(f, "only a V1.3 file can have this"),
        }
    }
}

impl core::error::Error for Error {}

/// The order banks are stored in: 5, 2, 0, 1, 3, 4, then 6 to 111.
pub fn bank_order() -> impl Iterator<Item = u8> {
    [5, 2, 0, 1, 3, 4].into_iter().chain(6..BANKS)
}

/// Whether a file with these loading screens can have a palette. The loader
/// skips the palette if there is a ULA or Timex screen.
fn takes_palette(flags: u8) -> bool {
    flags & (LAYER2 | LORES | LARGE) != 0 && flags & (ULA | HIRES | HICOLOUR) == 0
}

/// Takes `len` bytes from the front of `rest`.
fn take(rest: &mut &[u8], len: usize, total: usize) -> Result<Vec<u8>, Error> {
    let Some((block, after)) = rest.split_at_checked(len) else {
        return Err(Error::TooShort {
            len: total,
            expected: total - rest.len() + len,
        });
    };
    *rest = after;
    Ok(block.to_vec())
}

/// Reads a header byte that must be 0 or 1.
fn flag(header: &[u8; HEADER_LEN], offset: usize) -> Result<bool, Error> {
    match header[offset] {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(Error::BadFlag { offset, value }),
    }
}

/// Adds a block to the file, once its length is checked.
fn put(
    out: &mut Vec<u8>,
    block: &'static str,
    data: Option<&Vec<u8>>,
    expected: usize,
) -> Result<(), Error> {
    let Some(data) = data else { return Ok(()) };
    if data.len() != expected {
        return Err(Error::BadLength {
            block,
            len: data.len(),
            expected,
        });
    }
    out.extend(data);
    Ok(())
}

impl Nex {
    /// Read a `.nex` file.
    ///
    /// # Errors
    ///
    /// Returns an error for a file without the marker, a version other than
    /// V1.0 to V1.3, a file shorter than its header says, or a header that
    /// disagrees with itself or uses bytes its version does not.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        if !data.starts_with(MAGIC) {
            return Err(Error::NotNex);
        }
        let Some((header, mut rest)) = data.split_first_chunk::<HEADER_LEN>() else {
            return Err(Error::TooShort {
                len: data.len(),
                expected: HEADER_LEN,
            });
        };
        let version = match &header[4..8] {
            b"V1.0" => Version::V1_0,
            b"V1.1" => Version::V1_1,
            b"V1.2" => Version::V1_2,
            b"V1.3" => Version::V1_3,
            _ => return Err(Error::UnsupportedVersion(field(header, 4))),
        };
        let v1_3 = version == Version::V1_3;
        let mut unused = if v1_3 { 159..508 } else { 143..HEADER_LEN };
        if let Some(offset) = unused.find(|&offset| header[offset] != 0) {
            return Err(Error::Unused { offset });
        }
        let word = |at| u16::from_le_bytes(field(header, at));
        let long = |at| u32::from_le_bytes(field(header, at));

        let (flags, large) = (header[10], header[152]);
        let large_known = match (flags & LARGE != 0, large) {
            (false, 0) => true,
            (true, 1..=3) => v1_3 && flags & !(LARGE | NO_PALETTE) == 0,
            _ => false,
        };
        if !large_known || flags & 32 != 0 {
            return Err(Error::UnsupportedScreen { flags, large });
        }
        let mut block = |present: bool, len| {
            present
                .then(|| take(&mut rest, len, data.len()))
                .transpose()
        };
        let no_palette = flags & NO_PALETTE != 0;
        let palette = block(!no_palette && takes_palette(flags), PALETTE_LEN)?;
        let screens = Screens {
            layer2: block(flags & LAYER2 != 0, LAYER2_LEN)?,
            ula: block(flags & ULA != 0, ULA_LEN)?,
            lores: block(flags & LORES != 0, DOUBLE_LEN)?,
            hires: block(flags & HIRES != 0, DOUBLE_LEN)?,
            hicolour: block(flags & HICOLOUR != 0, DOUBLE_LEN)?,
        };
        let pixels = block(matches!(large, 1 | 2), LARGE_LEN)?;
        let screen = match (large, pixels) {
            (1, Some(pixels)) => Some(LargeScreen::Layer2x320(pixels)),
            (2, Some(pixels)) => Some(LargeScreen::Layer2x640(pixels)),
            (3, _) => Some(LargeScreen::Tilemap),
            _ => None,
        };
        let copper = block(flag(header, 153)?, COPPER_LEN)?;

        let start = (data.len() - rest.len()) as u32;
        if v1_3 && long(144) != start {
            return Err(Error::BanksOffset {
                offset: long(144),
                expected: start,
            });
        }
        let bank_flags = &header[18..130];
        let bank_flag = bank_flags.iter().find(|&&flag| flag != 0).copied();
        let bank_flag = bank_flag.unwrap_or(1);
        let mut banks = BTreeMap::new();
        for bank in bank_order() {
            match bank_flags[usize::from(bank)] {
                0 => {}
                value if value == bank_flag => {
                    banks.insert(bank, take(&mut rest, BANK_LEN, data.len())?);
                }
                value => {
                    let offset = 18 + usize::from(bank);
                    return Err(Error::BadFlag { offset, value });
                }
            }
        }
        let bank_count = (usize::from(header[9]) != banks.len()).then_some(header[9]);
        let checksum = match (flag(header, 143)?, long(508)) {
            (false, 0) => Checksum::None,
            (false, _) => return Err(Error::Unused { offset: 508 }),
            (true, stored) if checksum(data) == Some(stored) => Checksum::Correct,
            (true, stored) => Checksum::Other(stored),
        };
        Ok(Self {
            version,
            ram_required: header[8],
            border: header[11],
            sp: word(12),
            pc: word(14),
            extra_files: word(16),
            loading_bar: header[130],
            loading_bar_colour: header[131],
            bank_delay: header[132],
            start_delay: header[133],
            preserve_next_registers: header[134],
            core: field(header, 135),
            hires_colour: header[138],
            entry_bank: header[139],
            file_handle: word(140),
            preserve_expansion_bus: header[142],
            no_palette,
            palette,
            screens,
            banks,
            bank_count,
            bank_flag,
            extended: Extended {
                checksum,
                command_line: word(148),
                command_line_len: word(150),
                screen,
                copper,
                tilemap: field(header, 154),
                loading_bar_y: header[158],
            },
            trailing: rest.to_vec(),
        })
    }

    /// Write the program as a `.nex` file.
    ///
    /// The offset of the first bank is worked out here, and so are the number
    /// of banks and the checksum unless the program has its own.
    ///
    /// # Errors
    ///
    /// Returns an error when a block is the wrong length, a bank's number is
    /// too high or its flag is 0, the palette does not agree with the loading screen, or the
    /// file uses what its version does not have.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let v1_3 = self.version == Version::V1_3;
        if !v1_3 && self.extended != Extended::default() {
            return Err(Error::NeedsV1_3);
        }
        if let Some(&bank) = self.banks.keys().find(|&&bank| bank >= BANKS) {
            return Err(Error::BankNumber(bank));
        }
        if self.bank_flag == 0 {
            return Err(Error::BankFlag);
        }
        let Screens {
            layer2,
            ula,
            lores,
            hires,
            hicolour,
        } = &self.screens;
        let (large, pixels) = match &self.extended.screen {
            None => (0, None),
            Some(LargeScreen::Layer2x320(pixels)) => (1, Some(pixels)),
            Some(LargeScreen::Layer2x640(pixels)) => (2, Some(pixels)),
            Some(LargeScreen::Tilemap) => (3, None),
        };
        let mut flags = 0;
        for (present, bit) in [
            (layer2.is_some(), LAYER2),
            (ula.is_some(), ULA),
            (lores.is_some(), LORES),
            (hires.is_some(), HIRES),
            (hicolour.is_some(), HICOLOUR),
            (large != 0, LARGE),
        ] {
            if present {
                flags |= bit;
            }
        }
        if large != 0 && flags != LARGE {
            return Err(Error::UnsupportedScreen { flags, large });
        }
        if self.palette.is_some() != (takes_palette(flags) && !self.no_palette) {
            return Err(Error::Palette);
        }
        if self.no_palette {
            flags |= NO_PALETTE;
        }

        let mut out = vec![0; HEADER_LEN];
        put(&mut out, "palette", self.palette.as_ref(), PALETTE_LEN)?;
        put(&mut out, "Layer 2 screen", layer2.as_ref(), LAYER2_LEN)?;
        put(&mut out, "ULA screen", ula.as_ref(), ULA_LEN)?;
        put(&mut out, "LoRes screen", lores.as_ref(), DOUBLE_LEN)?;
        put(&mut out, "hi-res screen", hires.as_ref(), DOUBLE_LEN)?;
        put(&mut out, "hi-colour screen", hicolour.as_ref(), DOUBLE_LEN)?;
        put(&mut out, "large Layer 2 screen", pixels, LARGE_LEN)?;
        let copper = self.extended.copper.as_ref();
        put(&mut out, "copper code", copper, COPPER_LEN)?;
        let start = out.len() as u32;
        for bank in bank_order() {
            put(&mut out, "bank", self.banks.get(&bank), BANK_LEN)?;
        }
        out.extend(&self.trailing);

        let mut set = |at: usize, bytes: &[u8]| out[at..at + bytes.len()].copy_from_slice(bytes);
        set(0, MAGIC);
        set(
            4,
            match self.version {
                Version::V1_0 => b"V1.0",
                Version::V1_1 => b"V1.1",
                Version::V1_2 => b"V1.2",
                Version::V1_3 => b"V1.3",
            },
        );
        // At most 112, as every number is below `BANKS`.
        let count = self.bank_count.unwrap_or(self.banks.len() as u8);
        set(8, &[self.ram_required, count, flags, self.border]);
        set(12, &self.sp.to_le_bytes());
        set(14, &self.pc.to_le_bytes());
        set(16, &self.extra_files.to_le_bytes());
        for &bank in self.banks.keys() {
            set(18 + usize::from(bank), &[self.bank_flag]);
        }
        set(130, &[self.loading_bar, self.loading_bar_colour]);
        set(132, &[self.bank_delay, self.start_delay]);
        set(134, &[self.preserve_next_registers]);
        set(135, &self.core);
        set(138, &[self.hires_colour, self.entry_bank]);
        set(140, &self.file_handle.to_le_bytes());
        set(142, &[self.preserve_expansion_bus]);
        if v1_3 {
            let extended = &self.extended;
            set(143, &[u8::from(extended.checksum != Checksum::None)]);
            set(144, &start.to_le_bytes());
            set(148, &extended.command_line.to_le_bytes());
            set(150, &extended.command_line_len.to_le_bytes());
            set(152, &[large, u8::from(copper.is_some())]);
            set(154, &extended.tilemap);
            set(158, &[extended.loading_bar_y]);
            let sum = match extended.checksum {
                Checksum::None => 0,
                Checksum::Correct => crc::crc32c(&[&out[HEADER_LEN..], &out[..508]]),
                Checksum::Other(sum) => sum,
            };
            out[508..HEADER_LEN].copy_from_slice(&sum.to_le_bytes());
        }
        Ok(out)
    }
}

/// The checksum a V1.3 file should have: the CRC-32C of what follows its
/// header, then of the header up to the checksum itself. `None` if the file is
/// shorter than a header.
#[must_use]
pub fn checksum(file: &[u8]) -> Option<u32> {
    let (header, rest) = file.split_first_chunk::<HEADER_LEN>()?;
    Some(crc::crc32c(&[rest, &header[..508]]))
}

/// The `N` header bytes at `at`.
fn field<const N: usize>(header: &[u8; HEADER_LEN], at: usize) -> [u8; N] {
    let mut bytes = [0; N];
    bytes.copy_from_slice(&header[at..at + N]);
    bytes
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
