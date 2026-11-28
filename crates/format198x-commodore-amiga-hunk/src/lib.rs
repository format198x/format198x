//! Read AmigaDOS Hunk executables and predict their relocated bytes at supplied
//! addresses. See the [crate README](https://github.com/format198x/format198x/tree/main/crates/format198x-commodore-amiga-hunk)
//! for the supported records, evidence and limits.

use std::fmt;

const CODE: u32 = 1001;
const DATA: u32 = 1002;
const BSS: u32 = 1003;
const RELOC32: u32 = 1004;
const SYMBOL: u32 = 1008;
const END: u32 = 1010;
const HEADER: u32 = 1011;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub resident_names: Vec<Vec<u8>>,
    pub table_size: u32,
    pub first_hunk: u32,
    pub last_hunk: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPreference {
    Any,
    Chip,
    Fast,
    Explicit(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Code(Vec<u8>),
    Data(Vec<u8>),
    Bss { words: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: Vec<u8>,
    pub value: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelocationGroup {
    /// Absolute hunk number in the executable's table.
    pub target: u32,
    /// Byte offsets within the source hunk, in file order.
    pub offsets: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub number: u32,
    pub allocation_words: u32,
    pub memory: MemoryPreference,
    pub content: Content,
    pub symbols: Vec<Symbol>,
    pub relocations: Vec<RelocationGroup>,
}

/// Parsed executable. The parser validates its structural invariants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Executable {
    header: Header,
    hunks: Vec<Hunk>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub offset: usize,
    pub kind: ParseErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    Truncated,
    UnsupportedTag {
        tag: u32,
    },
    InvalidRange {
        table_size: u32,
        first: u32,
        last: u32,
    },
    ContentExceedsAllocation {
        words: u32,
        allocation_words: u32,
    },
    RelocationTarget {
        target: u32,
    },
    RelocationOffset {
        offset: u32,
    },
    MissingEnd,
    TrailingData {
        bytes: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Hunk executable at byte {}: {:?}",
            self.offset, self.kind
        )
    }
}

impl std::error::Error for ParseError {}

/// One hunk's bytes in the resulting memory image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedHunk {
    pub number: u32,
    pub base: u32,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedRelocation {
    pub source: u32,
    pub offset: u32,
    pub target: u32,
    pub target_base: u32,
    pub original: u32,
    pub relocated: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedImage {
    pub hunks: Vec<LoadedHunk>,
    pub relocations: Vec<AppliedRelocation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    BaseCount { expected: usize, actual: usize },
    LoadLimit { required: u64, limit: usize },
    AddressRange { hunk: u32, base: u32 },
    AllocationFailed,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot materialize Hunk executable: {self:?}")
    }
}

impl std::error::Error for LoadError {}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn error(&self, kind: ParseErrorKind) -> ParseError {
        ParseError {
            offset: self.offset,
            kind,
        }
    }

    fn words(&mut self, count: u32) -> Result<&'a [u8], ParseError> {
        let bytes = usize::try_from(u64::from(count) * 4).ok();
        let (head, tail) = bytes
            .and_then(|bytes| self.bytes.split_at_checked(bytes))
            .ok_or_else(|| self.error(ParseErrorKind::Truncated))?;
        self.bytes = tail;
        self.offset += head.len();
        Ok(head)
    }

    fn word(&mut self) -> Result<u32, ParseError> {
        let bytes: [u8; 4] = self.words(1)?.try_into().expect("exactly one longword");
        Ok(u32::from_be_bytes(bytes))
    }

    fn name(&mut self, words: u32) -> Result<Vec<u8>, ParseError> {
        let bytes = self.words(words)?;
        let end = bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
        Ok(bytes[..end].to_vec())
    }
}

impl Executable {
    /// Decode a complete executable from supported records. Offsets in errors
    /// are zero-based file byte offsets. Resident names are retained, while a
    /// relocation can only address a hunk supplied by this executable.
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let mut reader = Reader { bytes, offset: 0 };
        let tag = reader.word()?;
        if tag != HEADER {
            return Err(ParseError {
                offset: 0,
                kind: ParseErrorKind::UnsupportedTag { tag },
            });
        }
        let mut resident_names = Vec::new();
        loop {
            let words = reader.word()?;
            if words == 0 {
                break;
            }
            resident_names.push(reader.name(words)?);
        }
        let bounds_at = reader.offset;
        let table_size = reader.word()?;
        let first_hunk = reader.word()?;
        let last_hunk = reader.word()?;
        if first_hunk > last_hunk || last_hunk >= table_size {
            return Err(ParseError {
                offset: bounds_at,
                kind: ParseErrorKind::InvalidRange {
                    table_size,
                    first: first_hunk,
                    last: last_hunk,
                },
            });
        }
        let header = Header {
            resident_names,
            table_size,
            first_hunk,
            last_hunk,
        };

        let mut allocations = Vec::new();
        for _ in first_hunk..=last_hunk {
            let size = reader.word()?;
            let memory = match size >> 30 {
                0 => MemoryPreference::Any,
                1 => MemoryPreference::Chip,
                2 => MemoryPreference::Fast,
                _ => MemoryPreference::Explicit(reader.word()?),
            };
            allocations.push((size & 0x3fff_ffff, memory));
        }

        let mut hunks = Vec::new();
        for (number, (allocation_words, memory)) in (first_hunk..=last_hunk).zip(allocations) {
            hunks.push(parse_hunk(
                &mut reader,
                &header,
                number,
                allocation_words,
                memory,
            )?);
        }
        if !reader.bytes.is_empty() {
            return Err(reader.error(ParseErrorKind::TrailingData {
                bytes: reader.bytes.len(),
            }));
        }
        Ok(Self { header, hunks })
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    pub fn hunks(&self) -> &[Hunk] {
        &self.hunks
    }

    /// Build independent zero-filled allocations, copy CODE/DATA into them,
    /// and apply the recorded additions in file order. `bases` is in hunk
    /// order. `max_loaded_bytes` caps the sum of the allocations.
    ///
    /// Callers choose the addresses and manage placement and memory types.
    /// Relocating into BSS or an allocation tail starts with zero there.
    pub fn materialize(
        &self,
        bases: &[u32],
        max_loaded_bytes: usize,
    ) -> Result<LoadedImage, LoadError> {
        if bases.len() != self.hunks.len() {
            return Err(LoadError::BaseCount {
                expected: self.hunks.len(),
                actual: bases.len(),
            });
        }
        let required: u64 = self
            .hunks
            .iter()
            .map(|h| u64::from(h.allocation_words) * 4)
            .sum();
        if required > max_loaded_bytes as u64 {
            return Err(LoadError::LoadLimit {
                required,
                limit: max_loaded_bytes,
            });
        }
        for (hunk, &base) in self.hunks.iter().zip(bases) {
            if base % 2 != 0
                || u64::from(base) + u64::from(hunk.allocation_words) * 4 > (1_u64 << 32)
            {
                return Err(LoadError::AddressRange {
                    hunk: hunk.number,
                    base,
                });
            }
        }

        let mut hunks = Vec::new();
        let mut relocations = Vec::new();
        for (hunk, &base) in self.hunks.iter().zip(bases) {
            let size = hunk.allocation_words as usize * 4;
            let mut bytes = Vec::new();
            bytes
                .try_reserve_exact(size)
                .map_err(|_| LoadError::AllocationFailed)?;
            bytes.resize(size, 0);
            if let Content::Code(initial) | Content::Data(initial) = &hunk.content {
                bytes[..initial.len()].copy_from_slice(initial);
            }
            for group in &hunk.relocations {
                let target_base = bases[(group.target - self.header.first_hunk) as usize];
                relocations
                    .try_reserve(group.offsets.len())
                    .map_err(|_| LoadError::AllocationFailed)?;
                for &offset in &group.offsets {
                    let at = offset as usize;
                    let word: &mut [u8; 4] = (&mut bytes[at..at + 4])
                        .try_into()
                        .expect("validated relocation");
                    let original = u32::from_be_bytes(*word);
                    let relocated = original.wrapping_add(target_base);
                    *word = relocated.to_be_bytes();
                    relocations.push(AppliedRelocation {
                        source: hunk.number,
                        offset,
                        target: group.target,
                        target_base,
                        original,
                        relocated,
                    });
                }
            }
            hunks.push(LoadedHunk {
                number: hunk.number,
                base,
                bytes,
            });
        }
        Ok(LoadedImage { hunks, relocations })
    }
}

fn parse_hunk(
    reader: &mut Reader<'_>,
    header: &Header,
    number: u32,
    allocation_words: u32,
    memory: MemoryPreference,
) -> Result<Hunk, ParseError> {
    let tag_at = reader.offset;
    let tag = reader.word()?;
    // Executable segment type words may repeat the allocation memory flags.
    let kind = tag & 0x3fff_ffff;
    if !matches!(kind, CODE | DATA | BSS) {
        return Err(ParseError {
            offset: tag_at,
            kind: ParseErrorKind::UnsupportedTag { tag },
        });
    }
    let size_at = reader.offset;
    let words = reader.word()?;
    if words > allocation_words {
        return Err(ParseError {
            offset: size_at,
            kind: ParseErrorKind::ContentExceedsAllocation {
                words,
                allocation_words,
            },
        });
    }
    let content = match kind {
        CODE => Content::Code(reader.words(words)?.to_vec()),
        DATA => Content::Data(reader.words(words)?.to_vec()),
        _ => Content::Bss { words },
    };

    let mut hunk = Hunk {
        number,
        allocation_words,
        memory,
        content,
        symbols: Vec::new(),
        relocations: Vec::new(),
    };
    loop {
        if reader.bytes.is_empty() {
            return Err(reader.error(ParseErrorKind::MissingEnd));
        }
        let at = reader.offset;
        let tag = reader.word()?;
        match tag {
            END => return Ok(hunk),
            RELOC32 => read_relocations(reader, header, &mut hunk)?,
            SYMBOL => loop {
                let words = reader.word()?;
                if words == 0 {
                    break;
                }
                let name = reader.name(words)?;
                let value = reader.word()?;
                hunk.symbols.push(Symbol { name, value });
            },
            CODE | DATA | BSS => {
                return Err(ParseError {
                    offset: at,
                    kind: ParseErrorKind::MissingEnd,
                });
            }
            _ => {
                return Err(ParseError {
                    offset: at,
                    kind: ParseErrorKind::UnsupportedTag { tag },
                });
            }
        }
    }
}

fn read_relocations(
    reader: &mut Reader<'_>,
    header: &Header,
    hunk: &mut Hunk,
) -> Result<(), ParseError> {
    loop {
        let count = reader.word()?;
        if count == 0 {
            return Ok(());
        }
        let target_at = reader.offset;
        let target = reader.word()?;
        if !(header.first_hunk..=header.last_hunk).contains(&target) {
            return Err(ParseError {
                offset: target_at,
                kind: ParseErrorKind::RelocationTarget { target },
            });
        }
        let offsets_at = reader.offset;
        let mut offsets = Vec::new();
        for (i, word) in reader.words(count)?.as_chunks::<4>().0.iter().enumerate() {
            let offset = u32::from_be_bytes(*word);
            if offset % 2 != 0 || u64::from(offset) + 4 > u64::from(hunk.allocation_words) * 4 {
                return Err(ParseError {
                    offset: offsets_at + i * 4,
                    kind: ParseErrorKind::RelocationOffset { offset },
                });
            }
            offsets.push(offset);
        }
        hunk.relocations.push(RelocationGroup { target, offsets });
    }
}
