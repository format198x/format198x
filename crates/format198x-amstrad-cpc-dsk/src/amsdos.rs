//! AMSDOS files on an Amstrad CPC data-format disk, in a CPCEMU DSK.
//!
//! The layout was read back from a disk the CPC6128's own AMSDOS wrote. The
//! data format has no system tracks: sectors `&C1` to `&C9` on 40 tracks of
//! one side, with a 64-entry CP/M directory at the start and 178 KB for files.
//! `CAT` lists them, and `RUN"DISC` starts `DISC.BAS` or `DISC.BIN`.

use crate::cpm;

/// Bytes in the header AMSDOS puts before a program.
pub const HEADER_LENGTH: usize = 128;

/// The characters a name may use besides letters and digits.
const NAME_SYMBOLS: &[u8] = b"!#$&'+-@^`{}";

/// Ends a file: AMSDOS writes one after the last byte.
const END_OF_FILE: u8 = 0x1a;

/// Where Locomotive BASIC keeps a program, and the address `SAVE` gives it.
const BASIC_LOAD: u16 = 0x0170;

/// The order the sectors pass the head in, so the next one arrives in time.
const INTERLEAVE: [u8; 9] = [0, 5, 1, 6, 2, 7, 3, 8, 4];

/// What a file holds, as `SAVE` tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contents<'a> {
    /// A tokenised BASIC program (`SAVE"name"`).
    Basic(&'a [u8]),
    /// Machine code or other memory (`SAVE"name",B,…`).
    Binary {
        /// The bytes.
        data: &'a [u8],
        /// Where they load.
        load: u16,
        /// Where `RUN` starts them.
        entry: u16,
    },
    /// Plain text, such as a listing (`SAVE"name",A`). It has no header.
    Text(&'a [u8]),
}

/// A named file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File<'a> {
    /// Uppercase 8.3 name, such as `DISC.BAS`.
    pub name: &'a str,
    /// What it holds.
    pub contents: Contents<'a>,
}

/// The header AMSDOS puts before a program, for writing a file outside a
/// disk image.
///
/// [`master`] checks the fields it writes. [`Header::encode`] writes these as
/// they are, so it can also state unusual ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Header {
    /// The name as the directory holds it: eight characters, then three, both
    /// padded with spaces. Zeros leave it out.
    pub name: [u8; 11],
    /// What the file is: 0 for BASIC, 1 for protected BASIC and 2 for binary.
    pub file_type: u8,
    /// Where the file loads.
    pub load: u16,
    /// The file's length without this header. The field is 16 bits, so it
    /// can't state 65536.
    pub length: u16,
    /// Where `RUN` starts a binary file.
    pub entry: u16,
}

impl Header {
    /// The header's 128 bytes, with its checksum. The file's data follows it.
    #[must_use]
    pub fn encode(&self) -> [u8; HEADER_LENGTH] {
        let mut header = [0; HEADER_LENGTH];
        header[1..12].copy_from_slice(&self.name);
        header[18] = self.file_type;
        header[21..23].copy_from_slice(&self.load.to_le_bytes());
        header[24..26].copy_from_slice(&self.length.to_le_bytes());
        header[26..28].copy_from_slice(&self.entry.to_le_bytes());
        // The length again, as 24 bits, then the sum of everything before it.
        header[64..66].copy_from_slice(&self.length.to_le_bytes());
        let sum: u16 = header[..67].iter().map(|b| u16::from(*b)).sum();
        header[67..69].copy_from_slice(&sum.to_le_bytes());
        header
    }
}

/// Master files in caller order onto a fresh data-format disk.
///
/// No existing disk is edited. Files belong to user 0. Unused bytes are `&E5`,
/// as formatting leaves them.
///
/// # Errors
/// Rejects an empty list, invalid or duplicate names, empty files, programs
/// longer than 65,535 bytes or running past `&FFFF`, and files that overflow
/// the disk or its directory.
pub fn master(files: &[File<'_>]) -> Result<Vec<u8>, String> {
    if files.is_empty() {
        return Err("at least one file is required".into());
    }
    let mut stored = Vec::with_capacity(files.len());
    for file in files {
        let name = cpm::filename(file.name, NAME_SYMBOLS)?;
        stored.push((name, on_disk(&name, file)?));
    }
    let stored: Vec<_> = stored.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    let mut disk = vec![0xe5; usize::from(cpm::TRACKS) * cpm::TRACK_LENGTH];
    cpm::write_files(&mut disk, &stored, "AMSDOS data disk capacity exceeded")?;
    Ok(cpm::image(&disk, 0xc1, INTERLEAVE, 0x4e))
}

/// A file as its records hold it: any header, the data, and the end marker,
/// which also fills the last record.
fn on_disk(name: &[u8; 11], file: &File<'_>) -> Result<Vec<u8>, String> {
    let (data, header) = match file.contents {
        Contents::Basic(data) => (data, Some((0, BASIC_LOAD, 0))),
        Contents::Binary { data, load, entry } => (data, Some((2, load, entry))),
        Contents::Text(data) => (data, None),
    };
    if data.is_empty() {
        return Err(format!("empty file: {}", file.name));
    }
    let mut bytes = Vec::with_capacity(HEADER_LENGTH + data.len() + 128);
    if let Some((kind, load, entry)) = header {
        let length = u16::try_from(data.len())
            .ok()
            .filter(|n| u32::from(load) + u32::from(*n) <= 0x1_0000)
            .ok_or_else(|| format!("{} runs past the end of memory", file.name))?;
        let header = Header {
            name: *name,
            file_type: kind,
            load,
            length,
            entry,
        };
        bytes.extend(header.encode());
    }
    bytes.extend_from_slice(data);
    bytes.push(END_OF_FILE);
    bytes.resize(bytes.len().next_multiple_of(128), END_OF_FILE);
    Ok(bytes)
}
