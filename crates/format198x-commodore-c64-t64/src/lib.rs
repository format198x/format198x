//! Commodore 64 `T64` host-side tape containers: read and write.
//!
//! `T64` is not raw datasette pulse media. It is a file container that stores
//! one or more C64 program entries with load addresses and payload offsets.

const HEADER_LEN: usize = 0x40;
const ENTRY_LEN: usize = 0x20;

/// The signatures found at the start of real files. C64S wrote the last two,
/// and VICE accepts the same three.
const SIGNATURES: [&[u8]; 3] = [
    b"C64 tape image file",
    b"C64S tape file",
    b"C64S tape image file",
];

/// One loadable program entry extracted from a `T64` container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct T64Program {
    /// Entry name, one character per PETSCII byte, so every name reads and
    /// writes back exactly. Unshifted letters, digits and most punctuation
    /// are ASCII. Shifted letters are U+00C1 to U+00DA, not `a` to `z`.
    /// The spaces that pad it are removed.
    pub name: String,
    /// Start address recorded in the archive entry.
    pub start_address: u16,
    /// End address recorded in the archive entry.
    pub end_address: u16,
    /// Program payload bytes without the PRG load-address prefix.
    pub data: Vec<u8>,
}

impl T64Program {
    /// Returns this entry as a C64 PRG byte stream.
    #[must_use]
    pub fn prg_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.data.len() + 2);
        bytes.extend_from_slice(&self.start_address.to_le_bytes());
        bytes.extend_from_slice(&self.data);
        bytes
    }
}

/// Error surfaced while parsing one `T64` container.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum T64ParseError {
    /// The container is shorter than the fixed header.
    TooShort { expected: usize, actual: usize },

    /// The 32-byte signature is not recognized.
    InvalidSignature,

    /// One entry points outside the image.
    TruncatedEntryData,

    /// No loadable entries were present.
    NoLoadableEntries,
}
impl core::fmt::Display for T64ParseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooShort { expected, actual } => write!(
                f,
                "T64 image is too short: expected at least {expected} bytes, got {actual}"
            ),
            Self::InvalidSignature => write!(f, "T64 image has an invalid header signature"),
            Self::TruncatedEntryData => write!(f, "T64 entry data extends beyond the image"),
            Self::NoLoadableEntries => {
                write!(f, "T64 image does not contain any loadable program entries")
            }
        }
    }
}

impl std::error::Error for T64ParseError {}

/// Extracts the first loadable program entry from one `T64` image.
///
/// # Errors
///
/// Returns an error if the container is malformed or contains no loadable
/// entries.
pub fn extract_first_program(bytes: &[u8]) -> Result<T64Program, T64ParseError> {
    let used_entries = validate_header(bytes)?;
    for index in 0..used_entries {
        let base = HEADER_LEN + index * ENTRY_LEN;
        if base + ENTRY_LEN > bytes.len() {
            break;
        }
        if let Some(program) = parse_entry(bytes, base, used_entries)? {
            return Ok(program);
        }
    }
    Err(T64ParseError::NoLoadableEntries)
}

/// Extracts every loadable program entry from one `T64` image, in directory
/// order. `T64` is a multi-file container; most carry a single program, but
/// compilations and demo collections hold several.
///
/// # Errors
///
/// Returns an error if the container header is malformed or an entry's payload
/// extends past the image. An entry with a wrong/zero end address has its
/// length recovered rather than rejected. Returns
/// [`T64ParseError::NoLoadableEntries`] if no loadable type-1 entries are
/// present.
pub fn extract_programs(bytes: &[u8]) -> Result<Vec<T64Program>, T64ParseError> {
    let used_entries = validate_header(bytes)?;
    let mut programs = Vec::new();
    for index in 0..used_entries {
        let base = HEADER_LEN + index * ENTRY_LEN;
        if base + ENTRY_LEN > bytes.len() {
            break;
        }
        if let Some(program) = parse_entry(bytes, base, used_entries)? {
            programs.push(program);
        }
    }
    if programs.is_empty() {
        return Err(T64ParseError::NoLoadableEntries);
    }
    Ok(programs)
}

/// Validate the fixed header and return the used-entry count.
fn validate_header(bytes: &[u8]) -> Result<usize, T64ParseError> {
    if bytes.len() < HEADER_LEN {
        return Err(T64ParseError::TooShort {
            expected: HEADER_LEN,
            actual: bytes.len(),
        });
    }
    if !SIGNATURES.iter().any(|sig| bytes.starts_with(sig)) {
        return Err(T64ParseError::InvalidSignature);
    }
    Ok(u16::from_le_bytes([bytes[0x24], bytes[0x25]]) as usize)
}

/// The byte offset at which the payload of the entry loaded from `data_offset`
/// must stop: the smallest data offset of any other loadable entry that starts
/// later in the image, or the image end. Used to recover the length of an entry
/// whose recorded end address is wrong.
fn payload_boundary(bytes: &[u8], used_entries: usize, data_offset: usize) -> usize {
    let mut boundary = bytes.len();
    for index in 0..used_entries {
        let base = HEADER_LEN + index * ENTRY_LEN;
        if base + ENTRY_LEN > bytes.len() || bytes[base] != 1 {
            continue;
        }
        let offset = u32::from_le_bytes([
            bytes[base + 8],
            bytes[base + 9],
            bytes[base + 10],
            bytes[base + 11],
        ]) as usize;
        if offset > data_offset && offset < boundary {
            boundary = offset;
        }
    }
    boundary
}

/// Parse one directory entry at `base`. Returns `Ok(None)` for a non-program
/// (type != 1) or empty entry, `Ok(Some(_))` for a loadable one, or an error if
/// the entry's payload offset points outside the image.
fn parse_entry(
    bytes: &[u8],
    base: usize,
    used_entries: usize,
) -> Result<Option<T64Program>, T64ParseError> {
    if bytes[base] != 1 {
        return Ok(None);
    }

    let start_address = u16::from_le_bytes([bytes[base + 2], bytes[base + 3]]);
    let recorded_end = u16::from_le_bytes([bytes[base + 4], bytes[base + 5]]);

    let data_offset = u32::from_le_bytes([
        bytes[base + 8],
        bytes[base + 9],
        bytes[base + 10],
        bytes[base + 11],
    ]) as usize;
    if data_offset > bytes.len() {
        return Err(T64ParseError::TruncatedEntryData);
    }

    // Many T64 writers record a wrong or zero end address (commonly on the last
    // entry). When the recorded range is invalid, recover the payload length
    // from the next entry's data offset or the image end — matching VICE —
    // rather than rejecting the whole container.
    let data_len = if recorded_end > start_address {
        usize::from(recorded_end - start_address)
    } else {
        payload_boundary(bytes, used_entries, data_offset).saturating_sub(data_offset)
    };
    if data_len == 0 {
        return Ok(None);
    }

    let data_end = data_offset
        .checked_add(data_len)
        .ok_or(T64ParseError::TruncatedEntryData)?;
    if data_end > bytes.len() {
        return Err(T64ParseError::TruncatedEntryData);
    }

    // A recovered entry needs a consistent end address; clamp so it fits u16.
    let end_address = start_address.saturating_add(u16::try_from(data_len).unwrap_or(u16::MAX));
    let name = decode_name(&bytes[base + 0x10..base + 0x20]);
    Ok(Some(T64Program {
        name,
        start_address,
        end_address,
        data: bytes[data_offset..data_end].to_vec(),
    }))
}

/// Error surfaced while encoding a `T64` container.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum T64EncodeError {
    /// A name is too long for its field, holds a character above U+00FF, or
    /// ends in a space, which is the padding.
    InvalidName,
    /// There are more entries than the 16-bit directory count can hold.
    TooManyEntries,
    /// An entry's payload does not fit between its start address and `$FFFF`.
    EntryTooLong,
    /// The container would be larger than a 32-bit offset can address.
    ImageTooLarge,
    /// No programs were given; the reader rejects a container with no
    /// loadable entries.
    NoPrograms,
    /// A program has no data; the reader skips an entry with no payload, so
    /// the program would be lost.
    EmptyProgram,
}

impl core::fmt::Display for T64EncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidName => write!(
                f,
                "T64 names must fit their field, use only characters up to U+00FF, and not end in a space"
            ),
            Self::TooManyEntries => write!(f, "T64 directory holds at most 65535 entries"),
            Self::EntryTooLong => write!(f, "T64 entry payload runs past $FFFF"),
            Self::ImageTooLarge => write!(f, "T64 image exceeds 32-bit offsets"),
            Self::NoPrograms => write!(f, "a T64 image needs at least one program"),
            Self::EmptyProgram => write!(f, "a T64 program needs at least one byte of data"),
        }
    }
}

impl std::error::Error for T64EncodeError {}

/// Tape-name field width in the container header.
const TAPE_NAME_LEN: usize = 24;
/// Entry-name field width.
const ENTRY_NAME_LEN: usize = 16;

fn encode_name(name: &str, width: usize) -> Result<Vec<u8>, T64EncodeError> {
    let mut field = name
        .chars()
        .map(|c| u8::try_from(c).ok())
        .collect::<Option<Vec<u8>>>()
        .ok_or(T64EncodeError::InvalidName)?;
    // Trailing spaces are padding, so they would not read back.
    if field.len() > width || field.last() == Some(&b' ') {
        return Err(T64EncodeError::InvalidName);
    }
    field.resize(width, b' ');
    Ok(field)
}

/// Encodes programs as a `T64` container, in the given order.
///
/// The header carries the `C64 tape image file` signature, version `$0101`,
/// and a directory exactly as large as `programs`. Each entry is written as a
/// normal tape file (type 1) of PRG type (`$82`), with its end address
/// recomputed from the payload length. Payloads follow the directory back to
/// back.
///
/// # Errors
///
/// Returns an error if `programs` is empty, a program has no data, a name
/// cannot be written so that it reads back the same, a payload runs past
/// `$FFFF`, or the image outgrows the format's counters.
pub fn encode(tape_name: &str, programs: &[T64Program]) -> Result<Vec<u8>, T64EncodeError> {
    if programs.is_empty() {
        return Err(T64EncodeError::NoPrograms);
    }
    if programs.iter().any(|program| program.data.is_empty()) {
        return Err(T64EncodeError::EmptyProgram);
    }
    let count = u16::try_from(programs.len()).map_err(|_| T64EncodeError::TooManyEntries)?;
    let mut out = vec![0u8; HEADER_LEN + programs.len() * ENTRY_LEN];
    out[..19].copy_from_slice(b"C64 tape image file");
    out[0x20..0x22].copy_from_slice(&0x0101u16.to_le_bytes());
    out[0x22..0x24].copy_from_slice(&count.to_le_bytes());
    out[0x24..0x26].copy_from_slice(&count.to_le_bytes());
    out[0x28..0x28 + TAPE_NAME_LEN].copy_from_slice(&encode_name(tape_name, TAPE_NAME_LEN)?);
    for (index, program) in programs.iter().enumerate() {
        let len = u16::try_from(program.data.len()).map_err(|_| T64EncodeError::EntryTooLong)?;
        let end = program
            .start_address
            .checked_add(len)
            .ok_or(T64EncodeError::EntryTooLong)?;
        let offset = u32::try_from(out.len()).map_err(|_| T64EncodeError::ImageTooLarge)?;
        let base = HEADER_LEN + index * ENTRY_LEN;
        out[base] = 1;
        out[base + 1] = 0x82;
        out[base + 2..base + 4].copy_from_slice(&program.start_address.to_le_bytes());
        out[base + 4..base + 6].copy_from_slice(&end.to_le_bytes());
        out[base + 8..base + 12].copy_from_slice(&offset.to_le_bytes());
        out[base + 0x10..base + 0x20].copy_from_slice(&encode_name(&program.name, ENTRY_NAME_LEN)?);
        out.extend_from_slice(&program.data);
    }
    u32::try_from(out.len()).map_err(|_| T64EncodeError::ImageTooLarge)?;
    Ok(out)
}

/// A name, one character per byte, without the spaces that pad it.
fn decode_name(bytes: &[u8]) -> String {
    let name: String = bytes.iter().copied().map(char::from).collect();
    name.trim_end_matches(' ').to_owned()
}

/// The README's examples, run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    fn make_t64(name: &[u8], start: u16, data: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; 0x400];
        bytes[..19].copy_from_slice(b"C64 tape image file");
        bytes[0x22..0x24].copy_from_slice(&(1u16).to_le_bytes());
        bytes[0x24..0x26].copy_from_slice(&(1u16).to_le_bytes());
        bytes[0x40] = 1;
        bytes[0x41] = 0x82;
        bytes[0x42..0x44].copy_from_slice(&start.to_le_bytes());
        bytes[0x44..0x46].copy_from_slice(&(start + data.len() as u16).to_le_bytes());
        bytes[0x48..0x4C].copy_from_slice(&(0x400u32).to_le_bytes());
        bytes[0x50..0x60].fill(b' ');
        bytes[0x50..0x50 + name.len()].copy_from_slice(name);
        bytes.extend_from_slice(data);
        bytes
    }

    #[test]
    fn extracts_first_loadable_program() {
        let image = make_t64(b"HELLO", 0x0801, &[0x11, 0x22, 0x33]);
        let program = extract_first_program(&image).expect("synthetic T64 should parse");

        assert_eq!(program.name, "HELLO");
        assert_eq!(program.start_address, 0x0801);
        assert_eq!(program.end_address, 0x0804);
        assert_eq!(program.data, vec![0x11, 0x22, 0x33]);
        assert_eq!(program.prg_bytes(), vec![0x01, 0x08, 0x11, 0x22, 0x33]);
    }

    #[test]
    fn reads_every_signature_c64s_wrote() {
        for signature in [
            &b"C64S tape image file"[..],
            b"C64S tape file\r\nDemo tape\x1a......",
            b"C64 tape image file\r\n",
        ] {
            let mut image = make_t64(b"HELLO", 0x0801, &[0x11]);
            image[..32].fill(0);
            image[..signature.len()].copy_from_slice(signature);
            let program = extract_first_program(&image).expect("signature should be accepted");
            assert_eq!(program.data, vec![0x11]);
        }
    }

    /// Build a T64 with two type-1 program entries back to back.
    fn make_t64_two_entries() -> Vec<u8> {
        let mut bytes = vec![0; 0x400];
        bytes[..19].copy_from_slice(b"C64 tape image file");
        bytes[0x22..0x24].copy_from_slice(&(2u16).to_le_bytes()); // max entries
        bytes[0x24..0x26].copy_from_slice(&(2u16).to_le_bytes()); // used entries

        // Entry 0 at $40: "FIRST", $0801, payload [0xAA, 0xBB] at offset $300.
        bytes[0x40] = 1;
        bytes[0x42..0x44].copy_from_slice(&0x0801u16.to_le_bytes());
        bytes[0x44..0x46].copy_from_slice(&0x0803u16.to_le_bytes());
        bytes[0x48..0x4C].copy_from_slice(&0x300u32.to_le_bytes());
        bytes[0x50..0x60].copy_from_slice(b"FIRST           ");

        // Entry 1 at $60: "SECOND", $C000, payload [0xCC] at offset $302.
        bytes[0x60] = 1;
        bytes[0x62..0x64].copy_from_slice(&0xC000u16.to_le_bytes());
        bytes[0x64..0x66].copy_from_slice(&0xC001u16.to_le_bytes());
        bytes[0x68..0x6C].copy_from_slice(&0x302u32.to_le_bytes());
        bytes[0x70..0x80].copy_from_slice(b"SECOND          ");

        bytes[0x300] = 0xAA;
        bytes[0x301] = 0xBB;
        bytes[0x302] = 0xCC;
        bytes
    }

    #[test]
    fn extracts_all_program_entries() {
        let image = make_t64_two_entries();
        let programs = extract_programs(&image).expect("two-entry T64 should parse");
        assert_eq!(programs.len(), 2);
        assert_eq!(programs[0].name, "FIRST");
        assert_eq!(programs[0].data, vec![0xAA, 0xBB]);
        assert_eq!(programs[1].name, "SECOND");
        assert_eq!(programs[1].start_address, 0xC000);
        assert_eq!(programs[1].data, vec![0xCC]);
        // The first-entry helper still returns the first of the set.
        assert_eq!(
            extract_first_program(&image).expect("first entry").name,
            "FIRST"
        );
    }

    #[test]
    fn recovers_entry_with_bad_end_address_from_the_next_offset() {
        // Entry 0's recorded end == start (a common T64-writer bug). Its length
        // must be recovered from entry 1's data offset, and the container must
        // still yield both entries instead of erroring out.
        let mut image = make_t64_two_entries();
        image[0x44..0x46].copy_from_slice(&0x0801u16.to_le_bytes()); // end == start

        let programs = extract_programs(&image).expect("a bad end must not fail the container");
        assert_eq!(programs.len(), 2);
        assert_eq!(programs[0].name, "FIRST");
        assert_eq!(
            programs[0].data,
            vec![0xAA, 0xBB],
            "length recovered from the next entry's offset"
        );
        assert_eq!(programs[0].end_address, 0x0803);
        assert_eq!(programs[1].name, "SECOND");
    }

    #[test]
    fn recovers_single_bad_last_entry_to_the_image_end() {
        // A single entry whose recorded end is zero recovers its payload to EOF.
        let mut image = vec![0; 0x303];
        image[..19].copy_from_slice(b"C64 tape image file");
        image[0x24..0x26].copy_from_slice(&1u16.to_le_bytes());
        image[0x40] = 1;
        image[0x42..0x44].copy_from_slice(&0x0801u16.to_le_bytes());
        image[0x44..0x46].copy_from_slice(&0u16.to_le_bytes()); // end = 0 (bad)
        image[0x48..0x4C].copy_from_slice(&0x300u32.to_le_bytes());
        image[0x50..0x60].copy_from_slice(b"LAST            ");
        image[0x300..0x303].copy_from_slice(&[0xDE, 0xAD, 0xBE]);

        let program = extract_first_program(&image).expect("a bad-end entry recovers to EOF");
        assert_eq!(program.name, "LAST");
        assert_eq!(program.data, vec![0xDE, 0xAD, 0xBE]);
        assert_eq!(program.end_address, 0x0804);
    }

    #[test]
    fn extract_programs_rejects_empty_container() {
        let mut image = vec![0; HEADER_LEN];
        image[..19].copy_from_slice(b"C64 tape image file");
        assert_eq!(
            extract_programs(&image).expect_err("no entries"),
            T64ParseError::NoLoadableEntries
        );
    }

    #[test]
    fn rejects_bad_signature() {
        let err = extract_first_program(&[0; HEADER_LEN]).expect_err("bad signature must fail");
        assert_eq!(err, T64ParseError::InvalidSignature);
    }

    #[test]
    fn rejects_missing_entries() {
        let mut image = vec![0; HEADER_LEN];
        image[..19].copy_from_slice(b"C64 tape image file");
        let err = extract_first_program(&image).expect_err("empty image must fail");
        assert_eq!(err, T64ParseError::NoLoadableEntries);
    }

    #[test]
    fn encode_round_trips_several_programs() {
        let programs = vec![
            T64Program {
                name: "FIRST".to_owned(),
                start_address: 0x0801,
                end_address: 0x0803,
                data: vec![0xAA, 0xBB],
            },
            T64Program {
                name: "SECOND 2".to_owned(),
                start_address: 0xC000,
                end_address: 0xC001,
                data: vec![0xCC],
            },
        ];
        let image = encode("MY TAPE", &programs).expect("encodes");
        assert_eq!(extract_programs(&image).expect("reads back"), programs);
    }

    #[test]
    fn encode_refuses_no_programs_and_empty_programs() {
        // The reported inputs: zero programs, and a program with no data.
        assert_eq!(encode("TAPE", &[]), Err(T64EncodeError::NoPrograms));
        let program = |name: &str, data: Vec<u8>| T64Program {
            name: name.to_owned(),
            start_address: 0x0801,
            end_address: 0x0801,
            data,
        };
        assert_eq!(
            encode("TAPE", &[program("EMPTY", vec![])]),
            Err(T64EncodeError::EmptyProgram)
        );
        // An empty entry among others would have borrowed its neighbour's
        // bytes on reading back.
        assert_eq!(
            encode("TAPE", &[program("A", vec![1]), program("EMPTY", vec![])]),
            Err(T64EncodeError::EmptyProgram)
        );
        assert!(!T64EncodeError::NoPrograms.to_string().is_empty());
        assert!(!T64EncodeError::EmptyProgram.to_string().is_empty());
    }

    #[test]
    fn every_byte_of_a_name_reads_and_writes_back() {
        for byte in 0..=255u8 {
            let c = char::from(byte);
            for name in [format!("{c}AB"), format!("A{c}B"), format!("AB{c}")] {
                let program = T64Program {
                    name: name.clone(),
                    start_address: 0x0801,
                    end_address: 0x0802,
                    data: vec![1],
                };
                let result = encode(&name, std::slice::from_ref(&program));
                if name.ends_with(' ') {
                    assert_eq!(result, Err(T64EncodeError::InvalidName));
                } else {
                    let image = result.expect("encodes");
                    assert_eq!(image[0x28 + name.find(c).expect("c")], byte);
                    assert_eq!(extract_programs(&image), Ok(vec![program]));
                }
            }
        }
    }

    #[test]
    fn encode_rejects_unreadable_names_and_overlong_entries() {
        let program = |name: &str, start: u16, len: usize| T64Program {
            name: name.to_owned(),
            start_address: start,
            end_address: 0,
            data: vec![0; len],
        };
        assert_eq!(
            encode("€", &[program("OK", 0x0801, 1)]),
            Err(T64EncodeError::InvalidName)
        );
        assert_eq!(
            encode("OK ", &[program("OK", 0x0801, 1)]),
            Err(T64EncodeError::InvalidName)
        );
        assert_eq!(
            encode("OK", &[program("SEVENTEEN CHARS 1", 0x0801, 1)]),
            Err(T64EncodeError::InvalidName)
        );
        assert_eq!(
            encode("OK", &[program("BIG", 0xFFFF, 2)]),
            Err(T64EncodeError::EntryTooLong)
        );
        assert!(!T64EncodeError::ImageTooLarge.to_string().is_empty());
        assert!(!T64EncodeError::TooManyEntries.to_string().is_empty());
        assert!(!T64ParseError::TruncatedEntryData.to_string().is_empty());
    }

    #[test]
    fn encode_rejects_names_ending_in_a_space() {
        let program = |name: &str| T64Program {
            name: name.to_owned(),
            start_address: 0x0801,
            end_address: 0,
            data: vec![0; 1],
        };
        // The decoder trims trailing spaces, so these would not read back the same.
        for name in [" ", "  ", "E ", "AB "] {
            assert_eq!(
                encode(name, &[program("OK")]),
                Err(T64EncodeError::InvalidName)
            );
            assert_eq!(
                encode("OK", &[program(name)]),
                Err(T64EncodeError::InvalidName)
            );
        }
        // A leading space or an empty name still reads back the same.
        assert!(encode(" E", &[program(" F")]).is_ok());
        assert!(encode("", &[program("")]).is_ok());
    }
}
