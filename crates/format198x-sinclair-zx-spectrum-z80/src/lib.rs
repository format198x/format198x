//! ZX Spectrum `.z80` snapshots: read and write.
//!
//! Versions 1, 2 and 3 are covered, with the `ED ED` run-length compression
//! all three use. See
//! <https://worldofspectrum.org/faq/reference/z80format.htm>.
//!
//! # Layout
//!
//! Every version starts with the same 30-byte header. A non-zero PC at
//! offset 6 means version 1: one 48K block follows, compressed when bit 5 of
//! byte 12 is set and then ended by `00 ED ED 00`. A zero PC means version 2
//! or 3: a little-endian extension length at offset 30 (23 for version 2,
//! 54 or 55 for version 3), the real PC, the rest of the extension, and then
//! memory blocks. Each block is a length word (`$FFFF` for an uncompressed
//! 16K), a page number and the data.
//!
//! # Compression
//!
//! A run of five or more equal bytes, or of two or more `$ED`s, becomes
//! `ED ED count value`. A byte directly after a single literal `$ED` is never
//! the start of a run, so `ED 00 00 00 00 00` is written as `ED 00` and then
//! a run of four zeros, which itself stays literal.
//!
//! # SLT
//!
//! A version 2 or 3 snapshot may end with SLT ("super level loader") data:
//! three zero bytes and `SLT`, a table of entries (a 16-bit type, a 16-bit
//! identifier and a 32-bit length, ended by an entry of type 0), then each
//! entry's data in table order. Type 1 is a level's data, compressed like a
//! memory block, with the level number as its identifier. Type 3 is a
//! loading screen. The blocks are kept as stored, including types this
//! crate does not know.
//!
//! # What this crate does not decide
//!
//! The hardware mode's meaning depends on the version; [`Z80Snapshot::machine`]
//! and [`Z80Snapshot::interface`] apply the published table and the
//! "modify hardware" bit. How a machine loads a snapshot is the emulator's
//! business.

/// One 16K memory page.
pub const PAGE_LEN: usize = 0x4000;
/// SLT data type: a level's data.
pub const SLT_LEVEL: u16 = 1;
/// SLT data type: a loading screen.
pub const SLT_SCREEN: u16 = 3;
/// A Spectrum screen: bitmap and attributes.
const SCREEN_LEN: usize = 6912;
/// What introduces SLT data after the memory blocks.
const SLT_SIGNATURE: &[u8; 6] = b"\0\0\0SLT";
/// One SLT table entry: type, identifier and length.
const SLT_ENTRY_LEN: usize = 8;
/// Bytes in a version 1 memory image.
const V1_RAM_LEN: usize = 3 * PAGE_LEN;
/// The common header.
const HEADER_LEN: usize = 30;
/// Version 1's end-of-data marker.
const V1_END_MARKER: [u8; 4] = [0x00, 0xED, 0xED, 0x00];
/// Pages that hold a version 1 image, in address order: `$4000`, `$8000`,
/// `$C000`.
const V1_PAGES: [u8; 3] = [8, 4, 5];

/// Which version of the format a snapshot uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// Version 1: 48K only, a single memory block.
    V1,
    /// Version 2: a 23-byte extension.
    V2,
    /// Version 3: a 54-byte extension.
    V3,
    /// Version 3 with the 55-byte extension that adds the `$1FFD` byte.
    V3Plus3,
}

impl Version {
    /// The extension length the version writes, or `None` for version 1.
    #[must_use]
    pub fn extension_len(self) -> Option<usize> {
        match self {
            Self::V1 => None,
            Self::V2 => Some(23),
            Self::V3 => Some(54),
            Self::V3Plus3 => Some(55),
        }
    }
}

/// The computer a snapshot was taken on, per the published hardware table
/// and byte 37's "modify hardware" bit. An interface attached to it is
/// [`Interface`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Machine {
    /// 16K Spectrum: a 48K mode with the "modify hardware" bit set.
    Spectrum16K,
    /// 48K Spectrum.
    Spectrum48K,
    /// 48K with a SamRam.
    SamRam,
    /// 128K Spectrum.
    Spectrum128K,
    /// Spectrum +2: mode 12, or a 128K mode with the "modify hardware" bit
    /// set.
    SpectrumPlus2,
    /// Spectrum +2A: mode 13, or a +3 mode with the "modify hardware" bit
    /// set.
    SpectrumPlus2A,
    /// Spectrum +3 (mode 7, and mode 8 as some emulators wrongly wrote it).
    SpectrumPlus3,
    /// Pentagon 128K.
    Pentagon128,
    /// Scorpion 256K.
    Scorpion256,
    /// Didaktik Kompakt.
    DidaktikKompakt,
    /// Timex Computer 2048.
    Tc2048,
    /// Timex Computer 2068.
    Tc2068,
    /// Timex Sinclair 2068.
    Ts2068,
    /// A mode the table does not list.
    Unknown(u8),
}

/// An interface the hardware mode says is attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Interface {
    /// Sinclair Interface 1.
    Interface1,
    /// An M.G.T. disk interface, a DISCiPLE or +D (version 3 only; byte 86
    /// says which).
    Mgt,
}

/// The register set, with every bit the format keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Registers {
    /// AF; the file stores A first.
    pub af: u16,
    /// BC.
    pub bc: u16,
    /// DE.
    pub de: u16,
    /// HL.
    pub hl: u16,
    /// AF'; the file stores A' first.
    pub af_alt: u16,
    /// BC'.
    pub bc_alt: u16,
    /// DE'.
    pub de_alt: u16,
    /// HL'.
    pub hl_alt: u16,
    /// IX.
    pub ix: u16,
    /// IY.
    pub iy: u16,
    /// SP.
    pub sp: u16,
    /// PC.
    pub pc: u16,
    /// Interrupt vector register.
    pub i: u8,
    /// Refresh register, all eight bits.
    pub r: u8,
    /// IFF1.
    pub iff1: bool,
    /// IFF2.
    pub iff2: bool,
    /// Interrupt mode, 0 to 2.
    pub im: u8,
}

/// A `.z80` snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Z80Snapshot {
    /// Format version.
    pub version: Version,
    /// The registers.
    pub registers: Registers,
    /// Border colour, 0 to 7.
    pub border: u8,
    /// Byte 12, bit 4: the SamRom BASIC switched in.
    pub samrom: bool,
    /// Byte 29, bits 2 to 7: issue 2 emulation, double interrupt frequency,
    /// video synchronisation and joystick, kept as stored (bits 0 and 1 are
    /// zero here; they are the interrupt mode).
    pub emulator_flags: u8,
    /// For versions 2 and 3, the extension bytes after the PC (from the
    /// hardware mode on), kept as stored. Empty for version 1.
    pub extension: Vec<u8>,
    /// Memory pages in file order, each 16K, decompressed. A version 1
    /// image is pages 8, 4 and 5, the order of their addresses.
    pub pages: Vec<(u8, Vec<u8>)>,
    /// SLT data after the memory blocks, in table order; `None` when the
    /// file has none.
    pub slt: Option<Vec<SltBlock>>,
}

/// One block of SLT data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SltBlock {
    /// The data type: [`SLT_LEVEL`], [`SLT_SCREEN`], or another value, kept
    /// as stored.
    pub kind: u16,
    /// The identifier; for level data, the level number.
    pub id: u16,
    /// The data as stored. Level data is compressed like a memory block.
    pub data: Vec<u8>,
}

impl SltBlock {
    /// The data expanded: level data decompressed, and a loading screen
    /// decompressed unless it is stored at its full 6,912 bytes.
    #[must_use]
    pub fn expand(&self) -> Vec<u8> {
        if self.kind == SLT_SCREEN && self.data.len() == SCREEN_LEN {
            self.data.clone()
        } else {
            expand(&self.data)
        }
    }
}

/// Why a snapshot could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Z80Error {
    /// Shorter than the 30-byte header.
    TooShort,
    /// Version 2 or 3 data is shorter than its extension says.
    TruncatedExtension,
    /// An uncompressed version 1 image is shorter than 48K.
    TruncatedV1 {
        /// Bytes present after the header.
        len: usize,
    },
    /// On encode: the extension is not as long as the version requires.
    BadExtension,
    /// On encode: a page is not 16K, or a version 1 snapshot does not hold
    /// exactly pages 8, 4 and 5.
    BadPages,
    /// On encode: a version 1 snapshot has a PC of zero, which a reader
    /// would take for version 2 or 3.
    ZeroPcInV1,
    /// The extension length is not one the format defines: 23 for version
    /// 2, 54 or 55 for version 3.
    UnknownExtensionLength(u16),
    /// A compressed version 1 image has no `00 ED ED 00` end marker.
    MissingEndMarker,
    /// A version 1 image does not decompress to exactly 48K.
    V1Length {
        /// Bytes it decompresses to.
        len: usize,
    },
    /// Bytes follow the version 1 image or the SLT data.
    TrailingData {
        /// How many.
        len: usize,
    },
    /// A memory block's header or data runs past the end of the file.
    TruncatedBlock {
        /// Offset of the block in the file.
        at: usize,
    },
    /// A memory block does not decompress to exactly 16K.
    PageLength {
        /// The block's page number.
        page: u8,
        /// Bytes it decompresses to.
        len: usize,
    },
    /// A page number above 18, which no machine in the format has.
    UnknownPage(u8),
    /// The same page is stored twice.
    DuplicatePage(u8),
    /// The SLT table or one of its data blocks runs past the end of the
    /// file.
    TruncatedSlt,
    /// On encode: a version 1 snapshot carries SLT data, which only
    /// versions 2 and 3 can hold.
    SltInVersion1,
}

impl core::fmt::Display for Z80Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooShort => write!(f, "file too short for a .z80 header"),
            Self::TruncatedExtension => write!(f, "file too short for its .z80 extended header"),
            Self::TruncatedV1 { len } => {
                write!(f, ".z80 v1 uncompressed data too short: {len} bytes")
            }
            Self::BadExtension => write!(f, ".z80 extension length does not match its version"),
            Self::BadPages => write!(
                f,
                ".z80 pages must be 16K, and a v1 snapshot holds exactly pages 8, 4 and 5"
            ),
            Self::ZeroPcInV1 => write!(f, "a .z80 v1 snapshot cannot store a PC of zero"),
            Self::UnknownExtensionLength(len) => {
                write!(f, ".z80 extension length {len} is not 23, 54 or 55")
            }
            Self::MissingEndMarker => write!(f, ".z80 v1 compressed data has no end marker"),
            Self::V1Length { len } => {
                write!(f, ".z80 v1 data decompresses to {len} bytes, not 49152")
            }
            Self::TrailingData { len } => {
                write!(f, ".z80 data is followed by {len} more bytes")
            }
            Self::TruncatedBlock { at } => {
                write!(
                    f,
                    ".z80 memory block at offset {at} runs past the end of the file"
                )
            }
            Self::PageLength { page, len } => {
                write!(f, ".z80 page {page} decompresses to {len} bytes, not 16384")
            }
            Self::UnknownPage(page) => write!(f, ".z80 page number {page} is above 18"),
            Self::DuplicatePage(page) => write!(f, ".z80 page {page} is stored twice"),
            Self::TruncatedSlt => write!(f, ".z80 SLT data runs past the end of the file"),
            Self::SltInVersion1 => write!(f, "a .z80 v1 snapshot cannot hold SLT data"),
        }
    }
}

impl std::error::Error for Z80Error {}

fn read_u16(data: &[u8], pos: usize) -> u16 {
    u16::from_le_bytes([data[pos], data[pos + 1]])
}

impl Z80Snapshot {
    /// Parse a `.z80` file.
    ///
    /// A damaged file is refused, never repaired: memory the file does not
    /// hold is not made up. The one leniency is the format's own: a byte 12
    /// of `$FF` reads as 1.
    ///
    /// # Errors
    ///
    /// Returns an error when the header or extension is truncated, the
    /// extension length is not 23, 54 or 55, a version 1 image is not
    /// exactly 48K (or, compressed, has no end marker) or has bytes after
    /// it, or a memory block is cut short, does not decompress to 16K, has a
    /// page number above 18 or repeats a page.
    pub fn parse(data: &[u8]) -> Result<Self, Z80Error> {
        if data.len() < HEADER_LEN {
            return Err(Z80Error::TooShort);
        }
        // Byte 12 of $FF means 1, for compatibility with old writers.
        let byte12 = if data[12] == 0xFF { 1 } else { data[12] };
        let mut registers = Registers {
            af: u16::from_be_bytes([data[0], data[1]]),
            bc: read_u16(data, 2),
            hl: read_u16(data, 4),
            pc: read_u16(data, 6),
            sp: read_u16(data, 8),
            i: data[10],
            r: (data[11] & 0x7F) | ((byte12 & 0x01) << 7),
            de: read_u16(data, 13),
            bc_alt: read_u16(data, 15),
            de_alt: read_u16(data, 17),
            hl_alt: read_u16(data, 19),
            af_alt: u16::from_be_bytes([data[21], data[22]]),
            iy: read_u16(data, 23),
            ix: read_u16(data, 25),
            iff1: data[27] != 0,
            iff2: data[28] != 0,
            im: data[29] & 0x03,
        };
        let border = (byte12 >> 1) & 0x07;
        let samrom = byte12 & 0x10 != 0;
        let emulator_flags = data[29] & 0xFC;

        if registers.pc != 0 {
            let raw = &data[HEADER_LEN..];
            let (mem, used) = if byte12 & 0x20 != 0 {
                let end = v1_end(raw).ok_or(Z80Error::MissingEndMarker)?;
                (expand(&raw[..end]), end + V1_END_MARKER.len())
            } else {
                let mem = raw
                    .get(..V1_RAM_LEN)
                    .ok_or(Z80Error::TruncatedV1 { len: raw.len() })?;
                (mem.to_vec(), V1_RAM_LEN)
            };
            if mem.len() != V1_RAM_LEN {
                return Err(Z80Error::V1Length { len: mem.len() });
            }
            if raw.len() > used {
                return Err(Z80Error::TrailingData {
                    len: raw.len() - used,
                });
            }
            let pages = V1_PAGES
                .iter()
                .zip(mem.chunks(PAGE_LEN))
                .map(|(&page, chunk)| (page, chunk.to_vec()))
                .collect();
            return Ok(Self {
                version: Version::V1,
                registers,
                border,
                samrom,
                emulator_flags,
                extension: Vec::new(),
                pages,
                slt: None,
            });
        }

        if data.len() < HEADER_LEN + 4 {
            return Err(Z80Error::TruncatedExtension);
        }
        let version = match read_u16(data, 30) {
            23 => Version::V2,
            54 => Version::V3,
            55 => Version::V3Plus3,
            other => return Err(Z80Error::UnknownExtensionLength(other)),
        };
        let ext_end = 32 + usize::from(read_u16(data, 30));
        if data.len() < ext_end {
            return Err(Z80Error::TruncatedExtension);
        }
        registers.pc = read_u16(data, 32);
        let extension = data[34..ext_end].to_vec();

        let mut offset = ext_end;
        let mut pages: Vec<(u8, Vec<u8>)> = Vec::new();
        let mut slt = None;
        while offset < data.len() {
            let at = offset;
            if data[offset..].starts_with(SLT_SIGNATURE) {
                slt = Some(parse_slt(&data[offset + SLT_SIGNATURE.len()..])?);
                break;
            }
            if data.len() - offset < 3 {
                return Err(Z80Error::TruncatedBlock { at });
            }
            let block_len = usize::from(read_u16(data, offset));
            let page = data[offset + 2];
            offset += 3;
            let stored = if block_len == 0xFFFF {
                PAGE_LEN
            } else {
                block_len
            };
            let block = data
                .get(offset..offset + stored)
                .ok_or(Z80Error::TruncatedBlock { at })?;
            offset += stored;
            let mem = if block_len == 0xFFFF {
                block.to_vec()
            } else {
                expand(block)
            };
            if page > 18 {
                return Err(Z80Error::UnknownPage(page));
            }
            if mem.len() != PAGE_LEN {
                return Err(Z80Error::PageLength {
                    page,
                    len: mem.len(),
                });
            }
            if pages.iter().any(|(number, _)| *number == page) {
                return Err(Z80Error::DuplicatePage(page));
            }
            pages.push((page, mem));
        }
        Ok(Self {
            version,
            registers,
            border,
            samrom,
            emulator_flags,
            extension,
            pages,
            slt,
        })
    }

    /// The raw hardware mode, or `None` for version 1 (always a 48K).
    #[must_use]
    pub fn hardware_mode(&self) -> Option<u8> {
        self.extension.first().copied()
    }

    /// The computer the snapshot was taken on. Modes 3 to 6 mean different
    /// machines in versions 2 and 3; modes 7 and up, the extensions other
    /// emulators added, mean the same in both, since some of those emulators
    /// write version 2 files. Bit 7 of byte 37, "modify hardware", makes a
    /// 48K a 16K, a 128K a +2 and a +3 a +2A.
    #[must_use]
    pub fn machine(&self) -> Machine {
        let (machine, _) = self.hardware();
        if self.extension.get(3).is_some_and(|flags| flags & 0x80 != 0) {
            return match machine {
                Machine::Spectrum48K | Machine::SamRam => Machine::Spectrum16K,
                Machine::Spectrum128K => Machine::SpectrumPlus2,
                Machine::SpectrumPlus3 => Machine::SpectrumPlus2A,
                other => other,
            };
        }
        machine
    }

    /// The interface the hardware mode says is attached, if any.
    #[must_use]
    pub fn interface(&self) -> Option<Interface> {
        self.hardware().1
    }

    /// The hardware mode read with the table for this snapshot's version,
    /// before the "modify hardware" bit.
    fn hardware(&self) -> (Machine, Option<Interface>) {
        let Some(mode) = self.hardware_mode() else {
            return (Machine::Spectrum48K, None);
        };
        let interface1 = Some(Interface::Interface1);
        let mgt = Some(Interface::Mgt);
        if self.version == Version::V2 {
            match mode {
                3 => return (Machine::Spectrum128K, None),
                4 => return (Machine::Spectrum128K, interface1),
                5 | 6 => return (Machine::Unknown(mode), None),
                _ => {}
            }
        }
        match mode {
            0 => (Machine::Spectrum48K, None),
            1 => (Machine::Spectrum48K, interface1),
            2 => (Machine::SamRam, None),
            3 => (Machine::Spectrum48K, mgt),
            4 => (Machine::Spectrum128K, None),
            5 => (Machine::Spectrum128K, interface1),
            6 => (Machine::Spectrum128K, mgt),
            7 | 8 => (Machine::SpectrumPlus3, None),
            9 => (Machine::Pentagon128, None),
            10 => (Machine::Scorpion256, None),
            11 => (Machine::DidaktikKompakt, None),
            12 => (Machine::SpectrumPlus2, None),
            13 => (Machine::SpectrumPlus2A, None),
            14 => (Machine::Tc2048, None),
            15 => (Machine::Tc2068, None),
            128 => (Machine::Ts2068, None),
            other => (Machine::Unknown(other), None),
        }
    }

    /// The last `$7FFD` write, or `None` for version 1.
    #[must_use]
    pub fn port_7ffd(&self) -> Option<u8> {
        self.extension.get(1).copied()
    }

    /// The selected AY register, when the extension holds it.
    #[must_use]
    pub fn ay_register(&self) -> Option<u8> {
        self.extension.get(4).copied()
    }

    /// The sixteen AY registers, when the extension holds them.
    #[must_use]
    pub fn ay_registers(&self) -> Option<[u8; 16]> {
        let bytes = self.extension.get(5..21)?;
        let mut regs = [0u8; 16];
        regs.copy_from_slice(bytes);
        Some(regs)
    }

    /// The last `$1FFD` write, in a 55-byte version 3 extension.
    #[must_use]
    pub fn port_1ffd(&self) -> Option<u8> {
        self.extension.get(52).copied()
    }

    /// The page with the given number.
    #[must_use]
    pub fn page(&self, number: u8) -> Option<&[u8]> {
        self.pages
            .iter()
            .find(|(n, _)| *n == number)
            .map(|(_, data)| data.as_slice())
    }

    /// Encode the snapshot, compressing memory when `compress` is set.
    ///
    /// For versions 2 and 3, a compressed page that would not be smaller is
    /// written uncompressed, as the format allows.
    ///
    /// # Errors
    ///
    /// Returns an error when the extension's length does not match the
    /// version, a page is not 16K, a page number is above 18
    /// ([`Z80Error::UnknownPage`]) or appears twice
    /// ([`Z80Error::DuplicatePage`]), a version 1 snapshot does not hold pages
    /// 8, 4 and 5, or its PC is zero. [`Z80Snapshot::parse`] rejects the
    /// last three kinds of file, so `encode` does not write them.
    pub fn encode(&self, compress: bool) -> Result<Vec<u8>, Z80Error> {
        if self.pages.iter().any(|(_, p)| p.len() != PAGE_LEN) {
            return Err(Z80Error::BadPages);
        }
        for (index, (number, _)) in self.pages.iter().enumerate() {
            if *number > 18 {
                return Err(Z80Error::UnknownPage(*number));
            }
            if self.pages[..index]
                .iter()
                .any(|(earlier, _)| earlier == number)
            {
                return Err(Z80Error::DuplicatePage(*number));
            }
        }
        let r = &self.registers;
        let v1 = self.version == Version::V1;
        if v1 && r.pc == 0 {
            return Err(Z80Error::ZeroPcInV1);
        }
        let mut out = Vec::with_capacity(HEADER_LEN + V1_RAM_LEN);
        out.extend_from_slice(&r.af.to_be_bytes());
        out.extend_from_slice(&r.bc.to_le_bytes());
        out.extend_from_slice(&r.hl.to_le_bytes());
        out.extend_from_slice(&(if v1 { r.pc } else { 0 }).to_le_bytes());
        out.extend_from_slice(&r.sp.to_le_bytes());
        out.push(r.i);
        out.push(r.r & 0x7F);
        let byte12 = (r.r >> 7)
            | ((self.border & 0x07) << 1)
            | (u8::from(self.samrom) << 4)
            | (u8::from(v1 && compress) << 5);
        out.push(byte12);
        for word in [r.de, r.bc_alt, r.de_alt, r.hl_alt] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.extend_from_slice(&r.af_alt.to_be_bytes());
        out.extend_from_slice(&r.iy.to_le_bytes());
        out.extend_from_slice(&r.ix.to_le_bytes());
        out.push(u8::from(r.iff1));
        out.push(u8::from(r.iff2));
        out.push((self.emulator_flags & 0xFC) | (r.im & 0x03));

        if v1 {
            let numbers: Vec<u8> = self.pages.iter().map(|(n, _)| *n).collect();
            if numbers != V1_PAGES {
                return Err(Z80Error::BadPages);
            }
            let mem: Vec<u8> = self
                .pages
                .iter()
                .flat_map(|(_, p)| p.iter().copied())
                .collect();
            if self.slt.is_some() {
                return Err(Z80Error::SltInVersion1);
            }
            if compress {
                out.extend_from_slice(&compress_block(&mem));
                out.extend_from_slice(&V1_END_MARKER);
            } else {
                out.extend_from_slice(&mem);
            }
            return Ok(out);
        }

        let ext_len = self.version.extension_len().unwrap_or(0);
        if self.extension.len() + 2 != ext_len {
            return Err(Z80Error::BadExtension);
        }
        // The extension length is 23, 54 or 55.
        #[allow(clippy::cast_possible_truncation)]
        out.extend_from_slice(&(ext_len as u16).to_le_bytes());
        out.extend_from_slice(&r.pc.to_le_bytes());
        out.extend_from_slice(&self.extension);
        for (number, page) in &self.pages {
            let packed = compress.then(|| compress_block(page));
            match packed {
                Some(packed) if packed.len() < PAGE_LEN => {
                    // Shorter than a page, so it fits a u16.
                    #[allow(clippy::cast_possible_truncation)]
                    out.extend_from_slice(&(packed.len() as u16).to_le_bytes());
                    out.push(*number);
                    out.extend_from_slice(&packed);
                }
                _ => {
                    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
                    out.push(*number);
                    out.extend_from_slice(page);
                }
            }
        }
        if let Some(blocks) = &self.slt {
            out.extend_from_slice(SLT_SIGNATURE);
            for block in blocks {
                out.extend_from_slice(&block.kind.to_le_bytes());
                out.extend_from_slice(&block.id.to_le_bytes());
                // No .z80 file holds 4G of data.
                #[allow(clippy::cast_possible_truncation)]
                out.extend_from_slice(&(block.data.len() as u32).to_le_bytes());
            }
            out.extend_from_slice(&[0; SLT_ENTRY_LEN]);
            for block in blocks {
                out.extend_from_slice(&block.data);
            }
        }
        Ok(out)
    }
}

/// Read SLT data after its signature: the table, then each entry's data.
/// The data must end the file.
fn parse_slt(data: &[u8]) -> Result<Vec<SltBlock>, Z80Error> {
    let mut entries = Vec::new();
    let mut at = 0;
    loop {
        let entry = data
            .get(at..at + SLT_ENTRY_LEN)
            .ok_or(Z80Error::TruncatedSlt)?;
        at += SLT_ENTRY_LEN;
        let kind = u16::from_le_bytes([entry[0], entry[1]]);
        if kind == 0 {
            break;
        }
        let id = u16::from_le_bytes([entry[2], entry[3]]);
        let len = u32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]);
        entries.push((kind, id, usize::try_from(len).unwrap_or(usize::MAX)));
    }
    let mut blocks = Vec::with_capacity(entries.len());
    for (kind, id, len) in entries {
        let block = data
            .get(at..at.saturating_add(len))
            .ok_or(Z80Error::TruncatedSlt)?;
        at += len;
        blocks.push(SltBlock {
            kind,
            id,
            data: block.to_vec(),
        });
    }
    if data.len() > at {
        return Err(Z80Error::TrailingData {
            len: data.len() - at,
        });
    }
    Ok(blocks)
}

/// Expand every `ED ED count value` run in `data`. A run cut off by the end
/// of the data is copied as it stands.
fn expand(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(PAGE_LEN);
    let mut i = 0;
    while i < data.len() {
        if i + 3 < data.len() && data[i] == 0xED && data[i + 1] == 0xED {
            out.extend(std::iter::repeat_n(data[i + 3], usize::from(data[i + 2])));
            i += 4;
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}

/// Where a compressed version 1 image's data ends: the first end marker
/// that starts a code, not one inside an `ED ED count value` run.
fn v1_end(data: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i < data.len() {
        if data[i..].starts_with(&V1_END_MARKER) {
            return Some(i);
        }
        i += if i + 3 < data.len() && data[i] == 0xED && data[i + 1] == 0xED {
            4
        } else {
            1
        };
    }
    None
}

/// Compress with `ED ED count value` runs.
fn compress_block(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    let mut after_literal_ed = false;
    while i < data.len() {
        let value = data[i];
        let run = data[i..]
            .iter()
            .take(255)
            .take_while(|&&b| b == value)
            .count();
        if !after_literal_ed && (run >= 5 || (value == 0xED && run >= 2)) {
            // `run` is at most 255 by the `take` above.
            #[allow(clippy::cast_possible_truncation)]
            out.extend_from_slice(&[0xED, 0xED, run as u8, value]);
            i += run;
            after_literal_ed = false;
        } else {
            out.push(value);
            i += 1;
            after_literal_ed = value == 0xED;
        }
    }
    out
}

/// The README's examples, run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    fn registers() -> Registers {
        Registers {
            af: 0x1234,
            bc: 0x5678,
            de: 0x9ABC,
            hl: 0xDEF0,
            af_alt: 0x1122,
            bc_alt: 0x3344,
            de_alt: 0x5566,
            hl_alt: 0x7788,
            ix: 0x99AA,
            iy: 0xBBCC,
            sp: 0xFF00,
            pc: 0x8000,
            i: 0x3F,
            r: 0xC5,
            iff1: true,
            iff2: false,
            im: 2,
        }
    }

    fn patterned_page(seed: u8) -> Vec<u8> {
        let mut page = vec![0u8; PAGE_LEN];
        for (i, b) in page.iter_mut().enumerate().take(300) {
            *b = (i as u8).wrapping_mul(seed);
        }
        page[400..410].fill(0xED);
        page[500] = 0xED;
        page[501..520].fill(0x00);
        page
    }

    fn v1() -> Z80Snapshot {
        Z80Snapshot {
            version: Version::V1,
            registers: registers(),
            border: 5,
            samrom: false,
            emulator_flags: 0x04,
            extension: Vec::new(),
            pages: V1_PAGES.iter().map(|&n| (n, patterned_page(n))).collect(),
            slt: None,
        }
    }

    fn v3(paged: u8) -> Z80Snapshot {
        let mut extension = vec![0u8; 53];
        extension[0] = 4; // 128K in version 3
        extension[1] = paged;
        extension[4] = 7;
        extension[5..21].copy_from_slice(&[1; 16]);
        extension[52] = 0x04;
        Z80Snapshot {
            version: Version::V3Plus3,
            registers: registers(),
            border: 2,
            samrom: true,
            emulator_flags: 0,
            extension,
            pages: (3..11).map(|n| (n, patterned_page(n))).collect(),
            slt: None,
        }
    }

    #[test]
    fn version_1_round_trips_compressed_and_not() {
        let snap = v1();
        for compress in [true, false] {
            let bytes = snap.encode(compress).expect("encodes");
            assert_eq!(bytes[12] & 0x20 != 0, compress);
            assert_eq!(Z80Snapshot::parse(&bytes), Ok(snap.clone()), "{compress}");
        }
        assert_eq!(snap.machine(), Machine::Spectrum48K);
        assert_eq!(snap.hardware_mode(), None);
        assert_eq!(snap.port_7ffd(), None);
        assert_eq!(snap.page(4).map(|p| p[1]), Some(4));
    }

    #[test]
    fn version_3_round_trips_with_the_extension_and_pages() {
        let snap = v3(0x10);
        for compress in [true, false] {
            let bytes = snap.encode(compress).expect("encodes");
            assert_eq!(Z80Snapshot::parse(&bytes), Ok(snap.clone()));
        }
        assert_eq!(snap.machine(), Machine::Spectrum128K);
        assert_eq!(snap.port_7ffd(), Some(0x10));
        assert_eq!(snap.ay_register(), Some(7));
        assert_eq!(snap.ay_registers(), Some([1; 16]));
        assert_eq!(snap.port_1ffd(), Some(0x04));
        let smaller = snap.encode(true).expect("encodes");
        assert!(smaller.len() < snap.encode(false).expect("encodes").len());
    }

    #[test]
    fn version_2_round_trips() {
        let mut snap = v3(0);
        snap.version = Version::V2;
        snap.extension.truncate(21);
        snap.extension[0] = 3;
        let bytes = snap.encode(true).expect("encodes");
        assert_eq!(Z80Snapshot::parse(&bytes), Ok(snap.clone()));
        assert_eq!(snap.machine(), Machine::Spectrum128K);
        assert_eq!(snap.port_1ffd(), None);
    }

    #[test]
    fn the_r_register_keeps_bit_seven_in_byte_twelve() {
        let bytes = v1().encode(false).expect("encodes");
        assert_eq!(bytes[11], 0x45);
        assert_eq!(bytes[12] & 0x01, 1);
        assert_eq!((bytes[12] >> 1) & 0x07, 5);
        assert_eq!(&bytes[0..2], &[0x12, 0x34], "A is stored first");
    }

    #[test]
    fn byte_twelve_of_ff_reads_as_one() {
        let mut bytes = v1().encode(false).expect("encodes");
        bytes[12] = 0xFF;
        let snap = Z80Snapshot::parse(&bytes).expect("parses");
        assert_eq!(snap.border, 0);
        assert_eq!(snap.registers.r & 0x80, 0x80);
    }

    #[test]
    fn compression_follows_the_ed_rules() {
        assert_eq!(compress_block(&[0xED, 0xED]), [0xED, 0xED, 2, 0xED]);
        assert_eq!(compress_block(&[1, 1, 1, 1]), [1, 1, 1, 1]);
        assert_eq!(compress_block(&[2; 5]), [0xED, 0xED, 5, 2]);
        // The byte after a lone ED is never the start of a run.
        assert_eq!(
            compress_block(&[0xED, 0, 0, 0, 0, 0]),
            [0xED, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            compress_block(&[0xED, 0, 0, 0, 0, 0, 0]),
            [0xED, 0, 0xED, 0xED, 5, 0]
        );
        // A run straight after an ED run block may itself be a block.
        assert_eq!(
            compress_block(&[0xED, 0xED, 0, 0, 0, 0, 0]),
            [0xED, 0xED, 2, 0xED, 0xED, 0xED, 5, 0]
        );
        let long = vec![9u8; 600];
        assert_eq!(expand(&compress_block(&long)), long);
    }

    #[test]
    fn the_hardware_table_depends_on_the_version() {
        use Interface::{Interface1, Mgt};
        let mut snap = v3(0);
        let cases = [
            (0, Machine::Spectrum48K, None),
            (1, Machine::Spectrum48K, Some(Interface1)),
            (2, Machine::SamRam, None),
            (3, Machine::Spectrum48K, Some(Mgt)),
            (4, Machine::Spectrum128K, None),
            (5, Machine::Spectrum128K, Some(Interface1)),
            (6, Machine::Spectrum128K, Some(Mgt)),
            (7, Machine::SpectrumPlus3, None),
            (8, Machine::SpectrumPlus3, None),
            (9, Machine::Pentagon128, None),
            (10, Machine::Scorpion256, None),
            (11, Machine::DidaktikKompakt, None),
            (12, Machine::SpectrumPlus2, None),
            (13, Machine::SpectrumPlus2A, None),
            (14, Machine::Tc2048, None),
            (15, Machine::Tc2068, None),
            (128, Machine::Ts2068, None),
            (77, Machine::Unknown(77), None),
        ];
        for (mode, machine, interface) in cases {
            snap.extension[0] = mode;
            assert_eq!(snap.machine(), machine, "v3 mode {mode}");
            assert_eq!(snap.interface(), interface, "v3 mode {mode}");
        }
        // Version 2 differs from 3 at modes 3 to 6 only.
        snap.version = Version::V2;
        let v2 = [
            (3, Machine::Spectrum128K, None),
            (4, Machine::Spectrum128K, Some(Interface1)),
            (5, Machine::Unknown(5), None),
            (6, Machine::Unknown(6), None),
        ];
        for (mode, machine, interface) in v2 {
            snap.extension[0] = mode;
            assert_eq!(snap.machine(), machine, "v2 mode {mode}");
            assert_eq!(snap.interface(), interface, "v2 mode {mode}");
        }
        for (mode, machine, interface) in cases {
            if !(3..=6).contains(&mode) {
                snap.extension[0] = mode;
                assert_eq!(snap.machine(), machine, "v2 mode {mode}");
                assert_eq!(snap.interface(), interface, "v2 mode {mode}");
            }
        }
    }

    #[test]
    fn the_modify_hardware_bit_makes_a_16k_a_plus_2_or_a_plus_2a() {
        let mut snap = v3(0);
        snap.extension[3] = 0x80;
        let cases = [
            (0, Machine::Spectrum16K, None),
            (1, Machine::Spectrum16K, Some(Interface::Interface1)),
            (2, Machine::Spectrum16K, None),
            (3, Machine::Spectrum16K, Some(Interface::Mgt)),
            (4, Machine::SpectrumPlus2, None),
            (5, Machine::SpectrumPlus2, Some(Interface::Interface1)),
            (6, Machine::SpectrumPlus2, Some(Interface::Mgt)),
            (7, Machine::SpectrumPlus2A, None),
            (8, Machine::SpectrumPlus2A, None),
            (9, Machine::Pentagon128, None),
            (14, Machine::Tc2048, None),
            (128, Machine::Ts2068, None),
        ];
        for (mode, machine, interface) in cases {
            snap.extension[0] = mode;
            assert_eq!(snap.machine(), machine, "mode {mode}");
            assert_eq!(snap.interface(), interface, "mode {mode}");
        }
        snap.version = Version::V2;
        snap.extension[0] = 3;
        assert_eq!(snap.machine(), Machine::SpectrumPlus2, "v2 mode 3");
        // The other bits of byte 37 change nothing.
        snap.extension[3] = 0x7F;
        assert_eq!(snap.machine(), Machine::Spectrum128K, "v2 mode 3, bits 0-6");
    }

    #[test]
    fn truncated_files_are_refused() {
        assert_eq!(Z80Snapshot::parse(&[0; 10]), Err(Z80Error::TooShort));
        let mut header = vec![0u8; 32];
        assert_eq!(
            Z80Snapshot::parse(&header),
            Err(Z80Error::TruncatedExtension)
        );
        // A version 2 header whose 23-byte extension is missing.
        header[30] = 23;
        header.extend_from_slice(&[0, 0]);
        assert_eq!(
            Z80Snapshot::parse(&header),
            Err(Z80Error::TruncatedExtension)
        );
        let mut v1_raw = v1().encode(false).expect("encodes");
        v1_raw.truncate(1000);
        assert_eq!(
            Z80Snapshot::parse(&v1_raw),
            Err(Z80Error::TruncatedV1 { len: 970 })
        );
        for compress in [false, true] {
            let mut bytes = v3(0).encode(compress).expect("encodes");
            let whole = bytes.len();
            bytes.truncate(whole - 10);
            assert!(
                matches!(
                    Z80Snapshot::parse(&bytes),
                    Err(Z80Error::TruncatedBlock { .. })
                ),
                "a block cut short, compress {compress}"
            );
            // Two bytes of a block header left over.
            let mut bytes = v3(0).encode(compress).expect("encodes");
            bytes.extend_from_slice(&[0x10, 0x00]);
            assert_eq!(
                Z80Snapshot::parse(&bytes),
                Err(Z80Error::TruncatedBlock { at: whole })
            );
        }
    }

    #[test]
    fn an_extension_length_the_format_does_not_define_is_refused() {
        let mut bytes = v3(0).encode(false).expect("encodes");
        for len in [0u8, 21, 30, 56] {
            bytes[30] = len;
            assert_eq!(
                Z80Snapshot::parse(&bytes),
                Err(Z80Error::UnknownExtensionLength(u16::from(len)))
            );
        }
    }

    #[test]
    fn a_damaged_version_1_image_is_refused() {
        let header = v1().encode(false).expect("encodes")[..HEADER_LEN].to_vec();
        let compressed = |body: &[u8]| {
            let mut bytes = header.clone();
            bytes[12] |= 0x20;
            bytes.extend_from_slice(body);
            bytes
        };
        // Short data, with and without its end marker.
        assert_eq!(
            Z80Snapshot::parse(&compressed(&[0xED, 0xED, 3, 0x42, 0x07])),
            Err(Z80Error::MissingEndMarker)
        );
        assert_eq!(
            Z80Snapshot::parse(&compressed(&[0xED, 0xED, 3, 0x42, 0, 0xED, 0xED, 0])),
            Err(Z80Error::V1Length { len: 3 })
        );
        // A whole image, then bytes after its end marker.
        let mut bytes = v1().encode(true).expect("encodes");
        bytes.extend_from_slice(&[1, 2, 3]);
        assert_eq!(
            Z80Snapshot::parse(&bytes),
            Err(Z80Error::TrailingData { len: 3 })
        );
        let mut bytes = v1().encode(false).expect("encodes");
        bytes.push(9);
        assert_eq!(
            Z80Snapshot::parse(&bytes),
            Err(Z80Error::TrailingData { len: 1 })
        );
    }

    #[test]
    fn a_damaged_memory_block_is_refused() {
        // A compressed block that comes to 3 bytes, not 16K.
        let mut bytes = v3(0).encode(true).expect("encodes")[..32 + 55].to_vec();
        bytes.extend_from_slice(&[4, 0, 8, 0xED, 0xED, 3, 0x42]);
        assert_eq!(
            Z80Snapshot::parse(&bytes),
            Err(Z80Error::PageLength { page: 8, len: 3 })
        );
        let page = |number: u8| {
            let mut block = vec![0xFF, 0xFF, number];
            block.extend(std::iter::repeat_n(0, PAGE_LEN));
            block
        };
        let header = v3(0).encode(false).expect("encodes")[..32 + 55].to_vec();
        let mut twice = header.clone();
        twice.extend(page(5));
        twice.extend(page(5));
        assert_eq!(Z80Snapshot::parse(&twice), Err(Z80Error::DuplicatePage(5)));
        let mut unknown = header.clone();
        unknown.extend(page(19));
        assert_eq!(Z80Snapshot::parse(&unknown), Err(Z80Error::UnknownPage(19)));
        // Page 0, the 48K ROM, and page 18, a Scorpion's last, are fine.
        let mut rom = header;
        rom.extend(page(0));
        rom.extend(page(18));
        assert_eq!(Z80Snapshot::parse(&rom).expect("parses").pages.len(), 2);
    }

    fn with_slt() -> Z80Snapshot {
        let mut snap = v3(0);
        snap.slt = Some(vec![
            SltBlock {
                kind: SLT_LEVEL,
                id: 1,
                data: vec![0xED, 0xED, 200, 0x42, 7],
            },
            SltBlock {
                kind: SLT_LEVEL,
                id: 2,
                data: vec![1, 2, 3],
            },
            SltBlock {
                kind: SLT_SCREEN,
                id: 0,
                data: vec![0x55; SCREEN_LEN],
            },
            // A type this crate does not know is kept.
            SltBlock {
                kind: 9,
                id: 4,
                data: vec![9; 10],
            },
        ]);
        snap
    }

    #[test]
    fn slt_data_round_trips_and_expands() {
        let snap = with_slt();
        for compress in [true, false] {
            let bytes = snap.encode(compress).expect("encodes");
            assert_eq!(Z80Snapshot::parse(&bytes), Ok(snap.clone()), "{compress}");
        }
        let blocks = snap.slt.as_ref().expect("SLT data");
        let level = blocks[0].expand();
        assert_eq!(level.len(), 201);
        assert!(level[..200].iter().all(|&b| b == 0x42));
        assert_eq!(blocks[2].expand().len(), SCREEN_LEN);
        // A compressed screen expands; one stored whole is kept.
        let packed = SltBlock {
            kind: SLT_SCREEN,
            id: 0,
            data: vec![0xED, 0xED, 0xFF, 0, 0xED, 0xED, 0xFF, 0],
        };
        assert_eq!(packed.expand(), vec![0; 510]);
        // An empty table is still SLT data.
        let mut empty = v3(0);
        empty.slt = Some(Vec::new());
        let bytes = empty.encode(true).expect("encodes");
        assert_eq!(Z80Snapshot::parse(&bytes), Ok(empty));
    }

    #[test]
    fn damaged_slt_data_is_refused() {
        let bytes = with_slt().encode(true).expect("encodes");
        // Cut inside the last data block, then inside the table.
        assert_eq!(
            Z80Snapshot::parse(&bytes[..bytes.len() - 1]),
            Err(Z80Error::TruncatedSlt)
        );
        let table = bytes.len() - 10 - SCREEN_LEN - 3 - 5 - 5 * SLT_ENTRY_LEN;
        assert_eq!(
            Z80Snapshot::parse(&bytes[..table + 3]),
            Err(Z80Error::TruncatedSlt)
        );
        let mut longer = bytes;
        longer.extend_from_slice(&[1, 2]);
        assert_eq!(
            Z80Snapshot::parse(&longer),
            Err(Z80Error::TrailingData { len: 2 })
        );
        let mut snap = v1();
        snap.slt = Some(Vec::new());
        assert_eq!(snap.encode(true), Err(Z80Error::SltInVersion1));
    }

    #[test]
    fn encode_refuses_a_page_stored_twice() {
        // The reported case: the same page number twice.
        let mut snap = v3(0);
        snap.pages[1].0 = snap.pages[0].0;
        let number = snap.pages[0].0;
        for compress in [true, false] {
            assert_eq!(snap.encode(compress), Err(Z80Error::DuplicatePage(number)));
        }
        // Not just neighbours.
        let mut snap = v3(0);
        let last = snap.pages.len() - 1;
        snap.pages[last].0 = snap.pages[0].0;
        assert_eq!(snap.encode(true), Err(Z80Error::DuplicatePage(3)));
    }

    #[test]
    fn encode_refuses_a_page_number_the_reader_rejects() {
        let mut snap = v3(0);
        snap.pages[0].0 = 19;
        assert_eq!(snap.encode(true), Err(Z80Error::UnknownPage(19)));
        // Pages 0 and 18 are the format's own bounds and stay writable.
        let mut snap = v3(0);
        snap.pages[0].0 = 0;
        snap.pages[1].0 = 18;
        let bytes = snap.encode(true).expect("pages 0 and 18 are valid");
        assert_eq!(Z80Snapshot::parse(&bytes), Ok(snap));
    }

    #[test]
    fn encode_rejects_inconsistent_snapshots() {
        let mut snap = v1();
        snap.registers.pc = 0;
        assert_eq!(snap.encode(true), Err(Z80Error::ZeroPcInV1));
        let mut snap = v1();
        snap.pages.swap(0, 1);
        assert_eq!(snap.encode(true), Err(Z80Error::BadPages));
        let mut snap = v3(0);
        snap.pages[0].1.pop();
        assert_eq!(snap.encode(true), Err(Z80Error::BadPages));
        let mut snap = v3(0);
        snap.extension.pop();
        assert_eq!(snap.encode(true), Err(Z80Error::BadExtension));
        for e in [
            Z80Error::TooShort,
            Z80Error::TruncatedExtension,
            Z80Error::TruncatedV1 { len: 1 },
            Z80Error::BadExtension,
            Z80Error::BadPages,
            Z80Error::ZeroPcInV1,
            Z80Error::UnknownExtensionLength(21),
            Z80Error::MissingEndMarker,
            Z80Error::V1Length { len: 3 },
            Z80Error::TrailingData { len: 3 },
            Z80Error::TruncatedBlock { at: 3 },
            Z80Error::PageLength { page: 8, len: 3 },
            Z80Error::UnknownPage(19),
            Z80Error::DuplicatePage(5),
            Z80Error::TruncatedSlt,
            Z80Error::SltInVersion1,
        ] {
            assert!(!e.to_string().is_empty());
        }
        assert_eq!(Version::V1.extension_len(), None);
    }
}
