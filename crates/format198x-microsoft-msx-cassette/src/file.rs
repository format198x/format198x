//! Files: a record that names one, and the records that hold its contents.

use crate::{Error, Leader, Record};

/// The longest name a file can have.
pub const NAME_LENGTH: usize = 6;
/// Bytes in each record of a text file.
pub const TEXT_RECORD_LENGTH: usize = 256;

const MARK_LENGTH: usize = 10;
const HEADER_LENGTH: usize = MARK_LENGTH + NAME_LENGTH;
const PROGRAM: u8 = 0xd3;
const TEXT: u8 = 0xea;
const BINARY: u8 = 0xd0;
const END_OF_TEXT: u8 = 0x1a;
/// Zeros after a program's own end.
const PROGRAM_TAIL: usize = 7;

/// What a file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Contents {
    /// A stored BASIC program, as `CSAVE` writes and `CLOAD` reads. The bytes
    /// are the program as it sits in memory, up to and including the zero line
    /// link that ends it.
    Program(Vec<u8>),
    /// Text, such as a program saved with `SAVE"CAS:"`, which `LOAD"CAS:"` and
    /// `RUN"CAS:"` read. The end mark isn't part of it.
    Text(Vec<u8>),
    /// Machine code or other memory, as `BSAVE` writes and `BLOAD` reads.
    Binary {
        /// Where the first byte loads.
        load_address: u16,
        /// Where `BLOAD"CAS:",R` starts it.
        entry_address: u16,
        /// The bytes.
        data: Vec<u8>,
    },
}

/// One whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CassetteFile {
    /// Up to six bytes, without the spaces that pad it.
    pub name: Vec<u8>,
    /// What the file holds.
    pub contents: Contents,
}

/// Whether a record names a file. Old tapes often have a byte or two of noise
/// after the name, which a `.cas` image pads to eight, and the ROM ignores it.
/// Anything longer is contents: text can start with the same ten bytes, but its
/// records are 256 bytes long.
pub(crate) fn is_header(data: &[u8]) -> bool {
    (HEADER_LENGTH..=HEADER_LENGTH + 8).contains(&data.len())
        && matches!(data[0], PROGRAM | TEXT | BINARY)
        && data[..MARK_LENGTH].iter().all(|&b| b == data[0])
}

impl CassetteFile {
    /// The file's records, as the ROM writes them.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is too long, or the contents could not be
    /// read back: a program whose lines don't lead to its end, text that holds
    /// an end mark, or machine code that is empty or runs past `$FFFF`.
    pub fn to_records(&self) -> Result<Vec<Record>, Error> {
        if self.name.len() > NAME_LENGTH {
            return Err(Error::BadName(self.name.clone()));
        }
        let short = |data| Record {
            leader: Leader::Short,
            data,
        };
        let (mark, contents) = match &self.contents {
            Contents::Program(program) => {
                if program_length(program) != Some(program.len()) {
                    return Err(Error::BadProgram);
                }
                let mut data = program.clone();
                data.extend([0; PROGRAM_TAIL]);
                // Ten marks in a row would read back as a name.
                if is_header(&data) {
                    return Err(Error::BadProgram);
                }
                (PROGRAM, vec![short(data)])
            }
            Contents::Text(text) => {
                if text.contains(&END_OF_TEXT) {
                    return Err(Error::BadText);
                }
                let mut data = text.clone();
                data.push(END_OF_TEXT);
                data.resize(data.len().next_multiple_of(TEXT_RECORD_LENGTH), END_OF_TEXT);
                let blocks = data.chunks(TEXT_RECORD_LENGTH);
                (TEXT, blocks.map(|block| short(block.to_vec())).collect())
            }
            Contents::Binary {
                load_address,
                entry_address,
                data,
            } => {
                let last = data.len().checked_sub(1).ok_or(Error::Empty)?;
                let end = u16::try_from(usize::from(*load_address) + last)
                    .map_err(|_| Error::TooLong(data.len()))?;
                let mut bytes = Vec::with_capacity(6 + data.len());
                for address in [*load_address, end, *entry_address] {
                    bytes.extend(address.to_le_bytes());
                }
                bytes.extend(data);
                (BINARY, vec![short(bytes)])
            }
        };
        let mut header = vec![mark; MARK_LENGTH];
        header.extend(&self.name);
        header.resize(HEADER_LENGTH, b' ');
        let mut records = vec![Record {
            leader: Leader::Long,
            data: header,
        }];
        records.extend(contents);
        Ok(records)
    }

    /// Every file on a tape, from its records in order.
    ///
    /// Records that belong to no file are passed over: many commercial tapes
    /// load a small file like these, which then reads the rest itself. Each
    /// file is a result of its own, so a bad one doesn't hide the others.
    #[must_use]
    pub fn read_all(records: &[Record]) -> Vec<Result<Self, Error>> {
        let mut files = Vec::new();
        let mut at = 0;
        while let Some(record) = records.get(at) {
            at += 1;
            if !is_header(&record.data) {
                continue;
            }
            let rest = &records[at..];
            let next = rest.iter().position(|r| is_header(&r.data));
            let body = &rest[..next.unwrap_or(rest.len())];
            let name = &record.data[MARK_LENGTH..HEADER_LENGTH];
            let length = name.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
            files.push(contents(record.data[0], body).map(|contents| Self {
                name: name[..length].to_vec(),
                contents,
            }));
        }
        files
    }
}

fn contents(mark: u8, records: &[Record]) -> Result<Contents, Error> {
    let first = &records.first().ok_or(Error::MissingContents)?.data;
    match mark {
        PROGRAM => {
            let length = program_length(first).ok_or(Error::BadProgram)?;
            Ok(Contents::Program(first[..length].to_vec()))
        }
        TEXT => {
            let mut text = Vec::new();
            for record in records {
                let block = &record.data[..record.data.len().min(TEXT_RECORD_LENGTH)];
                let end = block.iter().position(|&b| b == END_OF_TEXT);
                text.extend(&block[..end.unwrap_or(block.len())]);
                if end.is_some() {
                    return Ok(Contents::Text(text));
                }
            }
            Err(Error::BadText)
        }
        _ => {
            let Some((head, data)) = first.split_first_chunk::<6>() else {
                return Err(Error::MissingContents);
            };
            let word = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
            let (start, end) = (word(0), word(2));
            let last = end
                .checked_sub(start)
                .ok_or(Error::BadAddresses { start, end })?;
            let expected = usize::from(last) + 1;
            let data = data.get(..expected).ok_or(Error::ShortBinary {
                expected,
                found: data.len(),
            })?;
            Ok(Contents::Binary {
                load_address: start,
                entry_address: word(4),
                data: data.to_vec(),
            })
        }
    }
}

/// How long the stored program at the start of these bytes is, up to and
/// including the zero link that ends it.
///
/// The links are addresses in the machine that saved the program, so this goes
/// by the lines instead. A zero ends a line, except inside a stored number.
fn program_length(bytes: &[u8]) -> Option<usize> {
    let mut at = 0;
    loop {
        if bytes.get(at..at + 2)? == [0, 0] {
            return Some(at + 2);
        }
        at += 4;
        let (mut quoted, mut raw) = (false, false);
        loop {
            let byte = *bytes.get(at)?;
            at += 1;
            match byte {
                0 => break,
                _ if raw => {}
                b'"' => quoted = !quoted,
                _ if quoted => {}
                // `REM` keeps the rest of its line as typed.
                0x8f => raw = true,
                0x0b..=0x0e | 0x1c => at += 2,
                0x0f => at += 1,
                0x1d => at += 4,
                0x1f => at += 8,
                _ => {}
            }
        }
    }
}
