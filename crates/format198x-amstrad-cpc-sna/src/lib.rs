//! Amstrad CPC `.sna` snapshots: read and write.
//!
//! A 256-byte header, then a dump of the CPC's memory. Words are stored low
//! byte first.
//!
//! ```text
//! offset  size  field
//! 00      8     "MV - SNA"
//! 08      8     unused
//! 10      1     snapshot version
//! 11      8     AF BC DE HL
//! 19      2     R, I
//! 1B      2     IFF0, IFF1
//! 1D      8     IX IY SP PC
//! 25      1     interrupt mode
//! 26      8     AF' BC' DE' HL'
//! 2E      1     Gate Array: selected ink
//! 2F      17    Gate Array: inks 0 to 15, then the border
//! 40      1     Gate Array: multi configuration
//! 41      1     Gate Array: RAM configuration
//! 42      1     CRTC: selected register
//! 43      18    CRTC: registers 0 to 17
//! 55      1     upper ROM number
//! 56      4     PIO: ports A, B and C, then control
//! 5A      1     PSG: selected register
//! 5B      16    PSG: registers 0 to 15
//! 6B      2     memory dump size in K: 64 or 128
//! 6D      1     CPC model              (from version 2)
//! 6E      1     interrupt number       (from version 2)
//! 6F      6     screen mode at each interrupt (from version 2)
//! 75      139   unused
//! ```
//!
//! Source: Marco Vieth, *CPCemu documentation* v1.6 beta (2001),
//! section 7.7.2, "Snapshot Files".

#![warn(missing_docs)]

use core::fmt;

/// Bytes in the header.
pub const HEADER_LEN: usize = 0x100;
/// The memory of a 64K CPC, and half that of a 128K one.
pub const BANK_LEN: usize = 0x1_0000;
/// What a snapshot starts with.
const MAGIC: &[u8; 8] = b"MV - SNA";

/// The Z80's registers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Registers {
    /// AF.
    pub af: u16,
    /// BC.
    pub bc: u16,
    /// DE.
    pub de: u16,
    /// HL.
    pub hl: u16,
    /// Refresh register.
    pub r: u8,
    /// Interrupt vector register.
    pub i: u8,
    /// The two interrupt flags, IFF0 then IFF1 as the format names them: 0
    /// for off and 1 for on. Any other value is kept as stored.
    pub iff: [u8; 2],
    /// IX.
    pub ix: u16,
    /// IY.
    pub iy: u16,
    /// SP.
    pub sp: u16,
    /// PC.
    pub pc: u16,
    /// Interrupt mode, 0 to 2.
    pub im: u8,
    /// AF'.
    pub af_alt: u16,
    /// BC'.
    pub bc_alt: u16,
    /// DE'.
    pub de_alt: u16,
    /// HL'.
    pub hl_alt: u16,
}

/// The Gate Array, with the RAM configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GateArray {
    /// The ink the next colour goes to.
    pub selected_ink: u8,
    /// The hardware colours of inks 0 to 15, then the border's.
    pub inks: [u8; 17],
    /// The multi configuration register: screen mode and ROMs.
    pub configuration: u8,
    /// The RAM configuration register, which pages a 128K CPC's memory.
    pub ram_configuration: u8,
}

/// The CRTC, which times the display.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Crtc {
    /// The selected register.
    pub selected: u8,
    /// Registers 0 to 17.
    pub registers: [u8; 18],
}

/// The PIO's ports, as they were last written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pio {
    /// Port A.
    pub a: u8,
    /// Port B.
    pub b: u8,
    /// Port C.
    pub c: u8,
    /// The control port.
    pub control: u8,
}

/// The PSG, the AY sound chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Psg {
    /// The selected register.
    pub selected: u8,
    /// Registers 0 to 15.
    pub registers: [u8; 16],
}

/// Which version of the header a snapshot has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// Version 1. [`Snapshot::model`], [`Snapshot::interrupt`] and
    /// [`Snapshot::modes`] mean nothing in it.
    V1 = 1,
    /// Version 2.
    V2 = 2,
}

/// A `.sna` snapshot, in the shape of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The header's version.
    pub version: Version,
    /// The Z80's registers.
    pub registers: Registers,
    /// The Gate Array.
    pub gate_array: GateArray,
    /// The CRTC.
    pub crtc: Crtc,
    /// The upper ROM's number.
    pub upper_rom: u8,
    /// The PIO.
    pub pio: Pio,
    /// The sound chip.
    pub psg: Psg,
    /// The CPC the snapshot was made on: 0 for a 464, 1 for a 664, 2 for a
    /// 6128 and 3 for unknown.
    pub model: u8,
    /// The latest of a frame's six interrupts, 0 to 5.
    pub interrupt: u8,
    /// The screen mode at each of the six interrupts.
    pub modes: [u8; 6],
    /// The memory: [`BANK_LEN`] bytes, or twice that. It is the RAM in order,
    /// whatever the RAM configuration pages in.
    pub ram: Vec<u8>,
    /// The unused bytes after the marker, 0 in a new snapshot.
    pub unused_start: [u8; 8],
    /// The unused bytes at the end of the header, 0 in a new snapshot.
    pub unused_end: [u8; 139],
}

/// Why a snapshot could not be read or written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The file does not start with `MV - SNA`.
    NotASnapshot,
    /// The file is shorter than its header, or than its header says.
    TooShort {
        /// Bytes present.
        len: usize,
        /// Bytes needed.
        expected: usize,
    },
    /// Bytes follow the memory dump.
    TrailingData {
        /// How many.
        len: usize,
    },
    /// The version is not 1 or 2.
    UnsupportedVersion(u8),
    /// The memory dump is not 64K or 128K. The number is the header's, in K.
    UnsupportedSize(u16),
    /// On encode: the memory is not 64K or 128K.
    BadRamLength {
        /// Bytes supplied.
        len: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASnapshot => write!(f, "this is not a CPC snapshot: no \"MV - SNA\" marker"),
            Self::TooShort { len, expected } => {
                write!(f, "snapshot too short: {len} bytes (need {expected})")
            }
            Self::TrailingData { len } => write!(f, "{len} bytes follow the snapshot's memory"),
            Self::UnsupportedVersion(version) => {
                write!(
                    f,
                    "snapshot version {version} is not supported, only 1 and 2"
                )
            }
            Self::UnsupportedSize(size) => {
                write!(f, "snapshot has {size}K of memory; it must be 64K or 128K")
            }
            Self::BadRamLength { len } => {
                write!(f, "memory is {len} bytes; it must be 65536 or 131072")
            }
        }
    }
}

impl core::error::Error for Error {}

impl Snapshot {
    /// A version 2 snapshot of `ram`, with everything else 0.
    #[must_use]
    pub fn new(ram: Vec<u8>) -> Self {
        Self {
            version: Version::V2,
            registers: Registers::default(),
            gate_array: GateArray::default(),
            crtc: Crtc::default(),
            upper_rom: 0,
            pio: Pio::default(),
            psg: Psg::default(),
            model: 0,
            interrupt: 0,
            modes: [0; 6],
            ram,
            unused_start: [0; 8],
            unused_end: [0; 139],
        }
    }

    /// Read a `.sna` file.
    ///
    /// # Errors
    ///
    /// Returns an error for a file without the marker, a version other than 1
    /// or 2, a memory size other than 64K or 128K, or a length that is not
    /// what the header says.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        if !data.starts_with(MAGIC) {
            return Err(Error::NotASnapshot);
        }
        if data.len() < HEADER_LEN {
            return Err(Error::TooShort {
                len: data.len(),
                expected: HEADER_LEN,
            });
        }
        let word = |at: usize| u16::from_le_bytes([data[at], data[at + 1]]);
        let version = match data[0x10] {
            1 => Version::V1,
            2 => Version::V2,
            other => return Err(Error::UnsupportedVersion(other)),
        };
        let size = word(0x6B);
        if !matches!(size, 64 | 128) {
            return Err(Error::UnsupportedSize(size));
        }
        let expected = HEADER_LEN + usize::from(size) * 1024;
        if data.len() < expected {
            return Err(Error::TooShort {
                len: data.len(),
                expected,
            });
        }
        if data.len() > expected {
            return Err(Error::TrailingData {
                len: data.len() - expected,
            });
        }
        Ok(Self {
            version,
            registers: Registers {
                af: word(0x11),
                bc: word(0x13),
                de: word(0x15),
                hl: word(0x17),
                r: data[0x19],
                i: data[0x1A],
                iff: field(data, 0x1B),
                ix: word(0x1D),
                iy: word(0x1F),
                sp: word(0x21),
                pc: word(0x23),
                im: data[0x25],
                af_alt: word(0x26),
                bc_alt: word(0x28),
                de_alt: word(0x2A),
                hl_alt: word(0x2C),
            },
            gate_array: GateArray {
                selected_ink: data[0x2E],
                inks: field(data, 0x2F),
                configuration: data[0x40],
                ram_configuration: data[0x41],
            },
            crtc: Crtc {
                selected: data[0x42],
                registers: field(data, 0x43),
            },
            upper_rom: data[0x55],
            pio: Pio {
                a: data[0x56],
                b: data[0x57],
                c: data[0x58],
                control: data[0x59],
            },
            psg: Psg {
                selected: data[0x5A],
                registers: field(data, 0x5B),
            },
            model: data[0x6D],
            interrupt: data[0x6E],
            modes: field(data, 0x6F),
            ram: data[HEADER_LEN..].to_vec(),
            unused_start: field(data, 0x08),
            unused_end: field(data, 0x75),
        })
    }

    /// Write the snapshot as a `.sna` file.
    ///
    /// # Errors
    ///
    /// Returns an error when the memory is not 64K or 128K.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let size: u16 = match self.ram.len() / BANK_LEN {
            banks @ (1 | 2) if self.ram.len().is_multiple_of(BANK_LEN) => 64 * banks as u16,
            _ => {
                return Err(Error::BadRamLength {
                    len: self.ram.len(),
                });
            }
        };
        let z80 = &self.registers;
        let mut out = Vec::with_capacity(HEADER_LEN + self.ram.len());
        out.extend(MAGIC);
        out.extend(self.unused_start);
        out.push(self.version as u8);
        out.extend(
            [z80.af, z80.bc, z80.de, z80.hl]
                .map(u16::to_le_bytes)
                .concat(),
        );
        out.extend([z80.r, z80.i]);
        out.extend(z80.iff);
        out.extend(
            [z80.ix, z80.iy, z80.sp, z80.pc]
                .map(u16::to_le_bytes)
                .concat(),
        );
        out.push(z80.im);
        let alternates = [z80.af_alt, z80.bc_alt, z80.de_alt, z80.hl_alt];
        out.extend(alternates.map(u16::to_le_bytes).concat());
        out.push(self.gate_array.selected_ink);
        out.extend(self.gate_array.inks);
        out.push(self.gate_array.configuration);
        out.push(self.gate_array.ram_configuration);
        out.push(self.crtc.selected);
        out.extend(self.crtc.registers);
        out.push(self.upper_rom);
        out.extend([self.pio.a, self.pio.b, self.pio.c, self.pio.control]);
        out.push(self.psg.selected);
        out.extend(self.psg.registers);
        out.extend(size.to_le_bytes());
        out.extend([self.model, self.interrupt]);
        out.extend(self.modes);
        out.extend(self.unused_end);
        out.extend(&self.ram);
        Ok(out)
    }
}

/// The `N` bytes at `at`, which the caller has checked are there.
fn field<const N: usize>(data: &[u8], at: usize) -> [u8; N] {
    let mut bytes = [0; N];
    bytes.copy_from_slice(&data[at..at + N]);
    bytes
}

/// The README's example, run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
