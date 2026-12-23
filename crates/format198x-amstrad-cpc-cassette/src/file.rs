//! Files: headers, and the blocks they describe.

use crate::{Error, Record, RecordKind};

/// Bytes in a header, before its record is padded to a segment.
pub const HEADER_LENGTH: usize = 64;
/// The longest name a header holds.
pub const NAME_LENGTH: usize = 16;
/// The most of a file the firmware puts in one block.
pub const BLOCK_LENGTH: usize = 2048;

/// What a file holds (*CPC464 Firmware*, section 8.4): bit 0 is protection,
/// bits 1 to 3 the contents, and bits 4 to 7 a version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileType(pub u8);

impl FileType {
    /// A tokenised BASIC program.
    pub const BASIC: Self = Self(0x00);
    /// Machine code or other memory. `RUN"` loads it and calls its entry.
    pub const BINARY: Self = Self(0x02);
    /// A screen image.
    pub const SCREEN: Self = Self(0x04);
    /// Text, such as a program saved with `SAVE"name",A`.
    pub const ASCII: Self = Self(0x16);

    /// Whether the file is protected, as `SAVE"name",P` makes it.
    #[must_use]
    pub const fn is_protected(self) -> bool {
        self.0 & 1 != 0
    }
}

/// The header before each block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// The file's name, padded with zeros.
    pub name: [u8; NAME_LENGTH],
    /// The block's number. A file's first is normally 1.
    pub block: u8,
    /// Whether this is the file's last block.
    pub last: bool,
    /// What the file holds.
    pub file_type: FileType,
    /// Bytes of the file in this block.
    pub data_length: u16,
    /// Where this block's data was saved from.
    pub location: u16,
    /// Whether this is the file's first block.
    pub first: bool,
    /// The whole file's length.
    pub total_length: u16,
    /// Where a machine-code program starts.
    pub entry_address: u16,
    /// Bytes 28 to 63, which the firmware leaves to programs.
    pub user: [u8; 36],
}

impl Header {
    /// The record that holds this header.
    #[must_use]
    pub fn to_record(&self) -> Record {
        let flag = |set| if set { 0xff } else { 0 };
        let mut data = Vec::with_capacity(HEADER_LENGTH);
        data.extend(self.name);
        data.extend([self.block, flag(self.last), self.file_type.0]);
        data.extend(self.data_length.to_le_bytes());
        data.extend(self.location.to_le_bytes());
        data.push(flag(self.first));
        data.extend(self.total_length.to_le_bytes());
        data.extend(self.entry_address.to_le_bytes());
        data.extend(self.user);
        Record::new(RecordKind::Header, data)
    }

    /// Read a header from its record. Bytes after the 64th are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`Error::NotAHeader`] for a data record, and
    /// [`Error::TooShort`] for one of fewer than 64 bytes.
    pub fn from_record(record: &Record) -> Result<Self, Error> {
        if record.kind != RecordKind::Header {
            return Err(Error::NotAHeader);
        }
        let Some(bytes) = record.data.first_chunk::<HEADER_LENGTH>() else {
            return Err(Error::TooShort(record.data.len()));
        };
        let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let mut name = [0; NAME_LENGTH];
        name.copy_from_slice(&bytes[..NAME_LENGTH]);
        let mut user = [0; 36];
        user.copy_from_slice(&bytes[28..]);
        Ok(Self {
            name,
            block: bytes[16],
            last: bytes[17] != 0,
            file_type: FileType(bytes[18]),
            data_length: word(19),
            location: word(21),
            first: bytes[23] != 0,
            total_length: word(24),
            entry_address: word(26),
            user,
        })
    }
}

/// One whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CassetteFile {
    /// Up to 16 bytes, without the padding. The CPC464 ROM ignores case when
    /// it looks for a name.
    pub name: Vec<u8>,
    /// What the file holds.
    pub file_type: FileType,
    /// Where its first byte was saved from, and loads by default.
    pub load_address: u16,
    /// Where a machine-code program starts.
    pub entry_address: u16,
    /// The contents.
    pub data: Vec<u8>,
}

impl CassetteFile {
    /// The file's records, a header and data for each block, as the firmware
    /// writes them.
    ///
    /// # Errors
    ///
    /// Returns [`Error::BadName`], [`Error::Empty`], or [`Error::TooLong`] when
    /// the file would run past address `$FFFF`.
    pub fn to_records(&self) -> Result<Vec<Record>, Error> {
        if self.name.len() > NAME_LENGTH || self.name.contains(&0) {
            return Err(Error::BadName(self.name.clone()));
        }
        if self.data.is_empty() {
            return Err(Error::Empty);
        }
        let too_long = || Error::TooLong(self.data.len());
        let total_length = u16::try_from(self.data.len()).map_err(|_| too_long())?;
        if u32::from(self.load_address) + u32::from(total_length) > 0x1_0000 {
            return Err(too_long());
        }
        let mut name = [0; NAME_LENGTH];
        name[..self.name.len()].copy_from_slice(&self.name);

        let blocks = self.data.len().div_ceil(BLOCK_LENGTH);
        let mut records = Vec::with_capacity(blocks * 2);
        let mut location = self.load_address;
        // 64 KB is at most 32 blocks, so the number can't wrap.
        for (block, data) in (1u8..).zip(self.data.chunks(BLOCK_LENGTH)) {
            let data_length = u16::try_from(data.len()).map_err(|_| too_long())?;
            let header = Header {
                name,
                block,
                last: usize::from(block) == blocks,
                file_type: self.file_type,
                data_length,
                location,
                first: block == 1,
                total_length,
                entry_address: self.entry_address,
                user: [0; 36],
            };
            records.push(header.to_record());
            records.push(Record::new(RecordKind::Data, data.to_vec()));
            location = location.wrapping_add(data_length);
        }
        Ok(records)
    }

    /// Every file on a tape, from its records in order.
    ///
    /// A file's type, load address and entry come from its first block. Later
    /// headers must carry the same name and the next number.
    ///
    /// # Errors
    ///
    /// Returns an error if a record is missing, short or out of order. One bad
    /// file fails the whole tape.
    pub fn read_all(records: &[Record]) -> Result<Vec<Self>, Error> {
        let mut files = Vec::new();
        let mut open: Option<(Self, Header)> = None;
        let mut records = records.iter();
        while let Some(record) = records.next() {
            let header = Header::from_record(record)?;
            let block = header.block;
            let data = records
                .next()
                .filter(|r| r.kind == RecordKind::Data)
                .ok_or(Error::MissingData { block })?;
            let data =
                data.data
                    .get(..usize::from(header.data_length))
                    .ok_or(Error::ShortData {
                        block,
                        expected: header.data_length,
                        found: data.data.len(),
                    })?;
            let mut file = match open.take() {
                None => {
                    if !header.first {
                        return Err(Error::WrongBlock {
                            found: block,
                            expected: 1,
                        });
                    }
                    let end = header.name.iter().rposition(|&b| b != 0);
                    Self {
                        name: header.name[..end.map_or(0, |i| i + 1)].to_vec(),
                        file_type: header.file_type,
                        load_address: header.location,
                        entry_address: header.entry_address,
                        data: Vec::new(),
                    }
                }
                Some((file, previous)) => {
                    let expected = previous.block.wrapping_add(1);
                    if block != expected || header.first || header.name != previous.name {
                        return Err(Error::WrongBlock {
                            found: block,
                            expected,
                        });
                    }
                    file
                }
            };
            file.data.extend_from_slice(data);
            if header.last {
                files.push(file);
            } else {
                open = Some((file, header));
            }
        }
        if open.is_some() {
            return Err(Error::Unfinished);
        }
        Ok(files)
    }
}
