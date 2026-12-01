//! SCL archives store the first 14 bytes of each TR-DOS directory entry,
//! followed by each file's complete sectors in catalogue order.
//!
//! See the [Playing AMD Copier guide excerpt in Virtual Worlds #1][guide].
//! Canonical archives end with a four-byte sum. Spectron also writes an
//! exact-length variant with no trailer.
//!
//! [guide]: https://zxpress.ru/en/ezines/virtual-worlds/01/complete-analysis-of-zx-spectrum-file-formats-used-on-the-internet-and-emulators-description-of-trd

use std::fmt;

const MAGIC: &[u8; 8] = b"SINCLAIR";
const FIRST_ENTRY: usize = MAGIC.len() + 1;
const ENTRY_SIZE: usize = 14;
const SECTOR_SIZE: usize = 256;

/// Check the ASCII archive signature.
#[must_use]
pub fn has_signature(bytes: &[u8]) -> bool {
    bytes
        .get(..MAGIC.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(MAGIC))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    TooManyFiles,
    SectorLength {
        file: usize,
        expected: usize,
        actual: usize,
    },
    InvalidSignature,
    Truncated {
        expected: usize,
        actual: usize,
    },
    TrailerLength {
        actual: usize,
    },
    BadChecksum {
        expected: u32,
        actual: u32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooManyFiles => f.write_str("SCL archive can hold at most 255 files"),
            Self::SectorLength {
                file,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "SCL file {file} requires {expected} sector bytes, got {actual}"
                )
            }
            Self::InvalidSignature => f.write_str("invalid SCL signature"),
            Self::Truncated { expected, actual } => {
                write!(
                    f,
                    "truncated SCL archive: expected {expected} bytes, got {actual}"
                )
            }
            Self::TrailerLength { actual } => {
                write!(f, "SCL trailer has {actual} bytes; expected zero or four")
            }
            Self::BadChecksum { expected, actual } => {
                write!(
                    f,
                    "bad SCL checksum: expected {expected:#010x}, got {actual:#010x}"
                )
            }
        }
    }
}

impl std::error::Error for Error {}

/// The presence of a trailing four-byte sum in an archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Integrity {
    Checksum,
    NoTrailer,
}

/// A TR-DOS descriptor followed by the file's padded sector data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File<'a> {
    pub header: &'a [u8; ENTRY_SIZE],
    pub sectors: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Archive<'a> {
    headers: &'a [[u8; ENTRY_SIZE]],
    payload: &'a [u8],
    integrity: Integrity,
}

impl<'a> Archive<'a> {
    #[must_use]
    pub const fn integrity(self) -> Integrity {
        self.integrity
    }

    /// The descriptor and padded sector bytes for each file in catalogue order.
    pub fn files(self) -> impl ExactSizeIterator<Item = File<'a>> {
        let mut offset = 0;
        self.headers.iter().map(move |header| {
            let end = offset + payload_size(header);
            let sectors = &self.payload[offset..end];
            offset = end;
            File { header, sectors }
        })
    }
}

fn payload_size(header: &[u8; ENTRY_SIZE]) -> usize {
    usize::from(header[ENTRY_SIZE - 1]) * SECTOR_SIZE
}

/// Read the catalogue and sectors without allocating.
///
/// # Errors
///
/// Rejects an invalid signature, truncated catalogue or sectors, an
/// unexpected trailer length, or a checksum mismatch. An exact-length
/// archive without a checksum is accepted for Spectron compatibility.
pub fn decode(bytes: &[u8]) -> Result<Archive<'_>, Error> {
    if !has_signature(bytes) {
        return Err(Error::InvalidSignature);
    }
    let count = *bytes.get(MAGIC.len()).ok_or(Error::Truncated {
        expected: FIRST_ENTRY,
        actual: bytes.len(),
    })?;
    let first_sector = FIRST_ENTRY + usize::from(count) * ENTRY_SIZE;
    let (headers, _) = bytes
        .get(FIRST_ENTRY..first_sector)
        .ok_or(Error::Truncated {
            expected: first_sector,
            actual: bytes.len(),
        })?
        .as_chunks::<ENTRY_SIZE>();
    let end = first_sector + headers.iter().map(payload_size).sum::<usize>();
    let payload = bytes.get(first_sector..end).ok_or(Error::Truncated {
        expected: end,
        actual: bytes.len(),
    })?;
    let integrity = match &bytes[end..] {
        [] => Integrity::NoTrailer,
        &[a, b, c, d] => {
            let actual = u32::from_le_bytes([a, b, c, d]);
            let expected = checksum(&bytes[..end]);
            if actual != expected {
                return Err(Error::BadChecksum { expected, actual });
            }
            Integrity::Checksum
        }
        trailer => {
            return Err(Error::TrailerLength {
                actual: trailer.len(),
            });
        }
    };
    Ok(Archive {
        headers,
        payload,
        integrity,
    })
}

/// Encode file descriptors and whole sectors in SCL catalogue order.
///
/// # Errors
///
/// Returns an error if the file count exceeds 255 or a file's payload length
/// differs from the number of sectors declared by its descriptor.
pub fn encode(files: &[File<'_>], integrity: Integrity) -> Result<Vec<u8>, Error> {
    let count = u8::try_from(files.len()).map_err(|_| Error::TooManyFiles)?;
    let mut length = FIRST_ENTRY + files.len() * ENTRY_SIZE;
    for (index, file) in files.iter().enumerate() {
        let expected = payload_size(file.header);
        if expected != file.sectors.len() {
            return Err(Error::SectorLength {
                file: index,
                expected,
                actual: file.sectors.len(),
            });
        }
        length += expected;
    }

    let trailer_size = match integrity {
        Integrity::Checksum => size_of::<u32>(),
        Integrity::NoTrailer => 0,
    };
    let mut bytes = Vec::with_capacity(length + trailer_size);
    bytes.extend_from_slice(MAGIC);
    bytes.push(count);
    for file in files {
        bytes.extend_from_slice(file.header);
    }
    for file in files {
        bytes.extend_from_slice(file.sectors);
    }
    if integrity == Integrity::Checksum {
        bytes.extend_from_slice(&checksum(&bytes).to_le_bytes());
    }
    Ok(bytes)
}

fn checksum(bytes: &[u8]) -> u32 {
    // At most 255 files of 255 sectors each, so even an all-$FF payload fits.
    bytes.iter().map(|&byte| u32::from(byte)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHECKSUM_SIZE: usize = size_of::<u32>();

    fn fixture() -> Vec<u8> {
        let mut bytes =
            b"SINCLAIR\x02FIRST   C\x00\x80\x00\x01\x01SECOND  C\x00\x90\x00\x02\x02".to_vec();
        bytes.extend_from_slice(&[0x11; 256]);
        bytes.extend_from_slice(&[0x22; 512]);
        // Computed over the signature, two descriptors and all sector bytes.
        bytes.extend_from_slice(&[0xd7, 0x5c, 0x00, 0x00]);
        bytes
    }

    #[test]
    fn reads_all_descriptors_and_padded_sectors() {
        let bytes = fixture();
        for (bytes, integrity) in [
            (&bytes[..], Integrity::Checksum),
            (&bytes[..bytes.len() - CHECKSUM_SIZE], Integrity::NoTrailer),
        ] {
            let archive = decode(bytes).expect("valid archive");
            assert_eq!(archive.integrity(), integrity);
            let files: Vec<_> = archive.files().collect();
            assert_eq!(
                encode(&files, archive.integrity()).expect("round trip"),
                bytes
            );
            assert_eq!(
                files,
                [
                    File {
                        header: b"FIRST   C\x00\x80\x00\x01\x01",
                        sectors: &[0x11; 256]
                    },
                    File {
                        header: b"SECOND  C\x00\x90\x00\x02\x02",
                        sectors: &[0x22; 512]
                    },
                ]
            );
        }
    }

    #[test]
    fn cannot_write_an_inconsistent_descriptor_or_file_count() {
        let file = File {
            header: b"FIRST   C\x00\x80\x00\x01\x01",
            sectors: &[],
        };
        assert_eq!(
            encode(&[file], Integrity::Checksum),
            Err(Error::SectorLength {
                file: 0,
                expected: 256,
                actual: 0
            })
        );
        assert_eq!(
            encode(&[file; 256], Integrity::NoTrailer),
            Err(Error::TooManyFiles)
        );
    }

    #[test]
    fn rejects_truncation_trailer_lengths_and_bad_checksums() {
        let mut bytes = fixture();
        let end = bytes.len() - CHECKSUM_SIZE;
        assert_eq!(decode(b"NOTSCL!!"), Err(Error::InvalidSignature));
        for truncated in [&bytes[..8], &bytes[..35], &bytes[..end - 1]] {
            assert!(matches!(decode(truncated), Err(Error::Truncated { .. })));
        }
        assert_eq!(
            decode(&bytes[..end + 3]),
            Err(Error::TrailerLength { actual: 3 })
        );
        bytes[end - 1] ^= 1;
        assert!(matches!(decode(&bytes), Err(Error::BadChecksum { .. })));
        bytes.push(0);
        assert_eq!(decode(&bytes), Err(Error::TrailerLength { actual: 5 }));
    }
}
