//! YM tunes: what a program sent to a sound chip, frame by frame.
//!
//! Arnaud Carré made the format for his ST-Sound player. Most tunes come from
//! the Atari ST, whose YM2149 gives the format its name. Others were recorded
//! from the Amstrad CPC or ZX Spectrum, whose AY-3-8910 takes the same
//! registers.
//!
//! | Version | What follows the four-letter name |
//! |---|---|
//! | `YM2!`, `YM3!` | 14 registers for every frame |
//! | `YM3b` | the same, then the frame to loop to, little-endian |
//! | `YM5!`, `YM6!` | a header, drum samples, three strings, and 16 bytes for every frame |
//!
//! The YM5 and YM6 header, whose numbers are big-endian:
//!
//! | Offset | Length | |
//! |---:|---:|---|
//! | 4 | 8 | `LeOnArD!` |
//! | 12 | 4 | frames |
//! | 16 | 4 | bit 0: registers are interleaved; bit 1: drums are signed; bit 2: drums are 4-bit |
//! | 20 | 2 | drum samples |
//! | 22 | 4 | chip clock in hertz |
//! | 26 | 2 | frames a second |
//! | 28 | 4 | the frame to loop to |
//! | 32 | 2 | bytes of extra data to skip |
//!
//! Interleaved files hold register 0 for every frame, then register 1, and so
//! on. YM2 and YM3 always do.
//!
//! Almost every `.ym` file is packed as an LHA archive with one file in it.
//! Unpack it first: this crate reads what is inside.

#![no_std]

extern crate alloc;

mod error;

use alloc::vec::Vec;

pub use error::Error;

/// The clock of the timers behind the effects, in hertz.
pub const TIMER_HZ: u32 = 2_457_600;
/// What the ST's sound chip runs at, in hertz.
pub const ATARI_ST_CLOCK: u32 = 2_000_000;

/// Which version of the format a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Version {
    /// Tunes by Mad Max, for his own player's drums and envelope.
    Ym2,
    Ym3,
    /// YM3 with a frame to loop to.
    Ym3b,
    Ym5,
    Ym6,
}

impl Version {
    /// Its name, such as `YM6`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Ym2 => "YM2",
            Self::Ym3 => "YM3",
            Self::Ym3b => "YM3b",
            Self::Ym5 => "YM5",
            Self::Ym6 => "YM6",
        }
    }
}

/// How often an effect acts: [`TIMER_HZ`] divided twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    /// 4, 10, 16, 50, 64, 100 or 200.
    pub divider: u8,
    /// 1 to 255.
    pub count: u8,
}

impl Timer {
    /// `None` when either half is zero, which leaves the timer stopped.
    fn new(divider: u8, count: u8) -> Option<Self> {
        let divider = *[0, 4, 10, 16, 50, 64, 100, 200].get(usize::from(divider))?;
        (divider > 0 && count > 0).then_some(Self { divider, count })
    }

    /// Ticks of the [`TIMER_HZ`] clock from one act to the next.
    #[must_use]
    pub fn period(self) -> u32 {
        u32::from(self.divider) * u32::from(self.count)
    }
}

/// Something a program did to the chip many times within a frame. Voices count
/// from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effect {
    /// Switch the voice's volume between `level` and 0 at every act.
    Sid { voice: u8, level: u8, timer: Timer },
    /// Play [`Ym::drums`]`[sample]` through the voice's volume, a value at
    /// every act. It carries on through later frames until it ends.
    Drum { voice: u8, sample: u8, timer: Timer },
    /// A short sine wave through the voice's volume. The file doesn't hold
    /// the wave.
    SinusSid { voice: u8, level: u8, timer: Timer },
    /// Write `shape` to the envelope shape register at every act, which
    /// restarts the envelope.
    SyncBuzzer { voice: u8, shape: u8, timer: Timer },
    /// A drum on voice 2 from Mad Max's own player. YM2 files give its number
    /// but don't hold its sound.
    MissingDrum { number: u8, timer: Option<Timer> },
}

/// One frame of a tune.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// Registers 0 to 12, holding only the bits the chip uses.
    pub registers: [u8; 13],
    /// What to write to register 13, the envelope shape. `None` leaves the
    /// envelope to carry on: any write restarts it, even of the same shape.
    pub envelope: Option<u8>,
    /// The effects that start, or go on, in this frame.
    pub effects: [Option<Effect>; 2],
}

/// A tune.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ym {
    pub version: Version,
    /// The chip's clock in hertz, never 0. YM2 and YM3 don't say, and are
    /// taken to be from the ST.
    pub clock: u32,
    /// Frames a second, never 0.
    pub rate: u16,
    /// The frame to go back to after the last. Always one the tune has.
    pub loop_frame: usize,
    /// Its name, in no stated character set. Empty before YM5.
    pub title: Vec<u8>,
    pub author: Vec<u8>,
    pub comment: Vec<u8>,
    /// Drum samples, as volumes from 0 to 15 if [`Self::drums_are_levels`],
    /// and otherwise as unsigned loudness from 0 to 255. Some can be empty.
    pub drums: Vec<Vec<u8>>,
    /// Whether the drums are already volumes to write to the chip.
    pub drums_are_levels: bool,
    /// Every frame's bytes as stored, never empty. [`Self::frame`] makes
    /// sense of them.
    pub frames: Vec<[u8; 16]>,
}

impl Ym {
    /// What the frame at `index` does, or `None` past the end.
    #[must_use]
    pub fn frame(&self, index: usize) -> Option<Frame> {
        let raw = self.frames.get(index)?;
        let mut registers: [u8; 13] = core::array::from_fn(|register| {
            let used = match register {
                1 | 3 | 5 => 0x0F,
                7 => 0x3F,
                6 | 8..=10 => 0x1F,
                _ => 0xFF,
            };
            raw.get(register).copied().unwrap_or(0) & used
        });
        let mut envelope = (raw[13] != 0xFF).then_some(raw[13] & 0x0F);
        let effects = match self.version {
            Version::Ym2 => {
                // Mad Max's player used one shape, and kept a drum's timer in
                // the coarse period's place.
                envelope = envelope.map(|_| 10);
                registers[12] = 0;
                let drum = (raw[10] & 0x80 != 0).then(|| Effect::MissingDrum {
                    number: raw[10] & 0x7F,
                    timer: Timer::new(1, raw[12]),
                });
                [drum, None]
            }
            Version::Ym3 | Version::Ym3b => [None; 2],
            Version::Ym5 => [
                self.effect(raw, raw[1] & 0x30, raw[6], raw[14]),
                self.effect(raw, raw[3] & 0x30 | 0x40, raw[8], raw[15]),
            ],
            Version::Ym6 => [
                self.effect(raw, raw[1], raw[6], raw[14]),
                self.effect(raw, raw[3], raw[8], raw[15]),
            ],
        };
        Some(Frame {
            registers,
            envelope,
            effects,
        })
    }

    /// Bits 4 and 5 of `code` are the voice, from 1, and bits 6 and 7 what it
    /// does. The divider is in the top three bits of its byte.
    fn effect(&self, raw: &[u8; 16], code: u8, divider: u8, count: u8) -> Option<Effect> {
        let voice = (code >> 4 & 3).checked_sub(1)?;
        let timer = Timer::new(divider >> 5, count)?;
        let volume = *raw.get(8 + usize::from(voice))?;
        let level = volume & 0x0F;
        Some(match code >> 6 {
            0 => Effect::Sid {
                voice,
                level,
                timer,
            },
            1 => {
                let sample = volume & 0x1F;
                // Some tunes ask for drums they don't have.
                self.drums
                    .get(usize::from(sample))
                    .filter(|drum| !drum.is_empty())?;
                Effect::Drum {
                    voice,
                    sample,
                    timer,
                }
            }
            2 => Effect::SinusSid {
                voice,
                level,
                timer,
            },
            _ => Effect::SyncBuzzer {
                voice,
                shape: level,
                timer,
            },
        })
    }
}

/// Reads a file from the front.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], Error> {
        let (taken, rest) = self.0.split_at_checked(len).ok_or(Error::Truncated)?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (taken, rest) = self.0.split_first_chunk().ok_or(Error::Truncated)?;
        self.0 = rest;
        Ok(*taken)
    }

    fn word(&mut self) -> Result<u16, Error> {
        self.array().map(u16::from_be_bytes)
    }

    fn long(&mut self) -> Result<u32, Error> {
        self.array().map(u32::from_be_bytes)
    }

    fn length(&mut self) -> Result<usize, Error> {
        usize::try_from(self.long()?).map_err(|_| Error::Truncated)
    }

    /// Up to the next zero, which is dropped.
    fn string(&mut self) -> Result<Vec<u8>, Error> {
        let end = self.0.iter().position(|&byte| byte == 0);
        let text = self.take(end.ok_or(Error::Truncated)?)?.to_vec();
        self.take(1)?;
        Ok(text)
    }
}

/// Read a tune. Bytes after it are ignored.
///
/// # Errors
///
/// [`Error::NotYm`] if the file isn't one, [`Error::Unsupported`] for formats
/// that share the family's name, and [`Error::BadHeader`] or
/// [`Error::Truncated`] for damaged tunes.
pub fn parse(bytes: &[u8]) -> Result<Ym, Error> {
    let (name, rest) = bytes.split_first_chunk::<4>().ok_or(Error::NotYm)?;
    let version = match name {
        b"YM2!" => return dump(Version::Ym2, rest),
        b"YM3!" => return dump(Version::Ym3, rest),
        b"YM3b" => return dump(Version::Ym3b, rest),
        b"YM4!" => return Err(Error::Unsupported("YM4")),
        b"YM5!" => Version::Ym5,
        b"YM6!" => Version::Ym6,
        b"MIX1" => return signed(rest, Err(Error::Unsupported("MIX1"))),
        b"YMT1" => return signed(rest, Err(Error::Unsupported("YMT1"))),
        b"YMT2" => return signed(rest, Err(Error::Unsupported("YMT2"))),
        _ => return Err(Error::NotYm),
    };
    signed(rest, Ok(()))?;
    let mut reader = Reader(rest);
    reader.take(8)?;
    let count = reader.length()?;
    let attributes = reader.long()?;
    let drum_count = reader.word()?;
    let clock = reader.long()?;
    let rate = reader.word()?;
    let loop_frame = reader.length()?;
    let extra = reader.word()?;
    reader.take(usize::from(extra))?;
    if clock == 0 || rate == 0 {
        return Err(Error::BadHeader);
    }
    let drums_are_levels = attributes & 4 != 0;
    let change = match attributes & 6 {
        2 => |byte: &u8| byte ^ 0x80,
        0 => |byte: &u8| *byte,
        _ => |byte: &u8| byte & 0x0F,
    };
    let mut drums = Vec::new();
    for _ in 0..drum_count {
        let len = reader.length()?;
        drums.push(reader.take(len)?.iter().map(change).collect());
    }
    let [title, author, comment] = [reader.string()?, reader.string()?, reader.string()?];
    let frames = frames(reader.0, count, 16, attributes & 1 != 0)?;
    Ok(Ym {
        version,
        clock,
        rate,
        loop_frame: if loop_frame < count { loop_frame } else { 0 },
        title,
        author,
        comment,
        drums,
        drums_are_levels,
        frames,
    })
}

/// `result`, if the check string is there.
fn signed<T>(rest: &[u8], result: Result<T, Error>) -> Result<T, Error> {
    if rest.starts_with(b"LeOnArD!") {
        result
    } else {
        Err(Error::NotYm)
    }
}

/// The versions before YM5, which are only registers.
fn dump(version: Version, rest: &[u8]) -> Result<Ym, Error> {
    let (data, loop_frame) = if version == Version::Ym3b {
        let (data, last) = rest.split_last_chunk().ok_or(Error::Truncated)?;
        (
            data,
            usize::try_from(u32::from_le_bytes(*last)).unwrap_or(0),
        )
    } else {
        (rest, 0)
    };
    let count = data.len() / 14;
    Ok(Ym {
        version,
        clock: ATARI_ST_CLOCK,
        rate: 50,
        loop_frame: if loop_frame < count { loop_frame } else { 0 },
        title: Vec::new(),
        author: Vec::new(),
        comment: Vec::new(),
        drums: Vec::new(),
        drums_are_levels: false,
        frames: frames(data, count, 14, true)?,
    })
}

fn frames(
    data: &[u8],
    count: usize,
    stored: usize,
    interleaved: bool,
) -> Result<Vec<[u8; 16]>, Error> {
    // Some interleaved files leave out some or all of the last two registers.
    let needed = count.checked_mul(if interleaved { 14 } else { stored });
    if count == 0 || needed.is_none_or(|needed| data.len() < needed) {
        return Err(Error::Truncated);
    }
    let at = |frame: usize, register: usize| {
        let index = if interleaved {
            register * count + frame
        } else {
            frame * stored + register
        };
        (register < stored)
            .then(|| data.get(index).copied())
            .flatten()
            .unwrap_or(0)
    };
    Ok((0..count)
        .map(|frame| core::array::from_fn(|register| at(frame, register)))
        .collect())
}
