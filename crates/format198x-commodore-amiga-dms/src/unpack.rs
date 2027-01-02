//! What DMS remembers from one track to the next, and the modes that use it.
//!
//! Every mode but the first two copies from text it has already unpacked, often from
//! earlier tracks. All of them keep that text in one buffer, each from its own place.

use crate::bits::{Bits, Damaged};
use crate::deep::Tree;
use crate::heavy::Heavy;
use crate::rle;

/// The track's packed data starts afresh after this one unless this is set.
const KEEP_HISTORY: u8 = 1;
/// A Heavy track's own codes come first. Without them it uses the last track's.
const NEW_CODES: u8 = 2;
/// A Heavy track had its runs packed first. In other modes that always happens.
const RUNS: u8 = 4;

/// How a track says it is packed.
pub(crate) struct Packing {
    pub(crate) mode: u8,
    pub(crate) flags: u8,
    /// The length once everything but the runs is unpacked.
    pub(crate) middle: usize,
    pub(crate) length: usize,
}

pub(crate) enum Failure {
    Damaged,
    UnknownMode,
}

impl From<Damaged> for Failure {
    fn from(_: Damaged) -> Self {
        Self::Damaged
    }
}

pub(crate) struct Unpacker {
    history: History,
    quick: u16,
    medium: u16,
    deep: u16,
    heavy: u16,
    tree: Tree,
    codes: Heavy,
}

impl Unpacker {
    pub(crate) fn new() -> Self {
        Self {
            history: History([0; HISTORY]),
            quick: QUICK_START,
            medium: MEDIUM_START,
            deep: DEEP_START,
            heavy: 0,
            tree: Tree::new(),
            codes: Heavy::new(),
        }
    }

    /// Forgets everything but the Heavy codes and last distance, as DMS does.
    fn reset(&mut self) {
        self.history.0[..CLEARED].fill(0);
        self.quick = QUICK_START;
        self.medium = MEDIUM_START;
        self.deep = DEEP_START;
        self.heavy = 0;
        self.tree = Tree::new();
    }

    pub(crate) fn track(&mut self, packed: &[u8], how: &Packing) -> Result<Vec<u8>, Failure> {
        let mut bits = Bits::new(packed);
        let out = match how.mode {
            0 => packed[..packed.len().min(how.length)].to_vec(),
            1 => rle::unpack(packed, how.length)?,
            2 => rle::unpack(&self.quick(&mut bits, how.middle)?, how.length)?,
            3 => rle::unpack(&self.medium(&mut bits, how.middle)?, how.length)?,
            4 => rle::unpack(&self.deep(&mut bits, how.middle)?, how.length)?,
            5 | 6 => {
                let heavy = self.heavy(&mut bits, how)?;
                if how.flags & RUNS == 0 {
                    heavy
                } else {
                    rle::unpack(&heavy, how.length)?
                }
            }
            _ => return Err(Failure::UnknownMode),
        };
        if how.flags & KEEP_HISTORY == 0 {
            self.reset();
        }
        Ok(out)
    }

    fn quick(&mut self, bits: &mut Bits<'_>, length: usize) -> Result<Vec<u8>, Damaged> {
        let mut out = Output::new(&mut self.history, self.quick, QUICK_SIZE, length);
        while !out.full() {
            if bits.bit()? == 1 {
                out.push(bits.byte()?);
            } else {
                let count = bits.bits(2)? + 2;
                out.copy(u16::from(bits.byte()?), count)?;
            }
        }
        self.quick = out.at.wrapping_add(5);
        Ok(out.data)
    }

    fn medium(&mut self, bits: &mut Bits<'_>, length: usize) -> Result<Vec<u8>, Damaged> {
        let mut out = Output::new(&mut self.history, self.medium, WHOLE, length);
        while !out.full() {
            if bits.bit()? == 1 {
                out.push(bits.byte()?);
            } else {
                // The low bits of the count's code are also the start of the distance's.
                let (count, start) = prefix(bits.byte()?, bits)?;
                let (high, low) = prefix(start, bits)?;
                out.copy(high << 8 | u16::from(low), count + 3)?;
            }
        }
        self.medium = out.at.wrapping_add(66);
        Ok(out.data)
    }

    fn deep(&mut self, bits: &mut Bits<'_>, length: usize) -> Result<Vec<u8>, Damaged> {
        let mut out = Output::new(&mut self.history, self.deep, WHOLE, length);
        while !out.full() {
            match self.tree.decode(bits)? {
                byte @ 0..=255 => out.push(byte as u8),
                count => {
                    let (high, low) = prefix(bits.byte()?, bits)?;
                    out.copy(high << 8 | u16::from(low), count - 253)?;
                }
            }
        }
        self.deep = out.at.wrapping_add(60);
        Ok(out.data)
    }

    fn heavy(&mut self, bits: &mut Bits<'_>, how: &Packing) -> Result<Vec<u8>, Damaged> {
        let heavy_2 = how.mode == 6;
        if how.flags & NEW_CODES != 0 {
            self.codes.read(bits, heavy_2)?;
        }
        let size = if heavy_2 { HEAVY_2_SIZE } else { HEAVY_1_SIZE };
        let mut out = Output::new(&mut self.history, self.heavy, size, how.middle);
        while !out.full() {
            match self.codes.symbol(bits)? {
                byte @ 0..=255 => out.push(byte as u8),
                count => out.copy(self.codes.distance(bits, heavy_2)?, count - 253)?,
            }
        }
        self.heavy = out.at;
        Ok(out.data)
    }
}

const HISTORY: usize = 0x4000;
/// A reset leaves the last few bytes of the buffer alone.
const CLEARED: usize = 0x3FC8;

/// How much of the buffer each mode goes round. Medium and Deep use all of it.
const QUICK_SIZE: u16 = 0x100;
const HEAVY_1_SIZE: u16 = 0x1000;
const HEAVY_2_SIZE: u16 = 0x2000;
const WHOLE: u16 = 0x4000;

const QUICK_START: u16 = 251;
const MEDIUM_START: u16 = 0x3FBE;
const DEEP_START: u16 = 0x3FC4;

struct History([u8; HISTORY]);

/// One track as it unpacks.
struct Output<'a> {
    history: &'a mut History,
    /// Where the next byte goes in the history, before going round.
    at: u16,
    mask: u16,
    length: usize,
    data: Vec<u8>,
}

impl<'a> Output<'a> {
    fn new(history: &'a mut History, at: u16, size: u16, length: usize) -> Self {
        Self {
            history,
            at,
            mask: size - 1,
            length,
            data: Vec::with_capacity(length),
        }
    }

    fn full(&self) -> bool {
        self.data.len() >= self.length
    }

    fn push(&mut self, byte: u8) {
        self.history.0[usize::from(self.at & self.mask)] = byte;
        self.at = self.at.wrapping_add(1);
        self.data.push(byte);
    }

    /// Repeats `count` bytes. A `distance` of 0 is the last byte written.
    fn copy(&mut self, distance: u16, count: u16) -> Result<(), Damaged> {
        if usize::from(count) > self.length - self.data.len() {
            return Err(Damaged);
        }
        let mut from = self.at.wrapping_sub(distance).wrapping_sub(1);
        for _ in 0..count {
            self.push(self.history.0[usize::from(from & self.mask)]);
            from = from.wrapping_add(1);
        }
        Ok(())
    }
}

/// Reads a code from LZHUF's fixed table, of which `start` is the first eight bits. Gives
/// the value, and the eight bits that follow its code.
///
/// The codes are 3 to 8 bits long. The shortest is for 0, and they count up from there.
fn prefix(start: u8, bits: &mut Bits<'_>) -> Result<(u16, u8), Damaged> {
    let (first_code, first_value, length) = match start {
        0x00..=0x1F => (0x00, 0, 3),
        0x20..=0x4F => (0x20, 1, 4),
        0x50..=0x8F => (0x50, 4, 5),
        0x90..=0xBF => (0x90, 12, 6),
        0xC0..=0xEF => (0xC0, 24, 7),
        0xF0..=0xFF => (0xF0, 48, 8),
    };
    let value = first_value + u16::from((start - first_code) >> (8 - length));
    let rest = (u16::from(start) << length) as u8 | bits.bits(length)? as u8;
    Ok((value, rest))
}
