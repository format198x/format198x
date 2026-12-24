//! The `-lh4-` to `-lh7-` decompressor.
//!
//! The data is a series of blocks. Each starts with a 16-bit count of the
//! symbols it holds, then three Huffman codes given by their code lengths:
//! one that packs the lengths of the next, one for literals and match
//! lengths, and one for match distances. Bits are read high bit first. The
//! four methods differ only in how far back a match can reach.

use crate::Error;
use alloc::vec::Vec;

/// Literals 0 to 255, then match lengths 3 to 256.
const SYMBOLS: usize = 256 + 254;
/// Code lengths 0 to 16, with 0 spelled three ways.
const LENGTH_SYMBOLS: usize = 19;
/// The most distance symbols any method has.
const MAX_DISTANCES: usize = 17;
const MAX_BITS: usize = 16;
/// Codes this long or shorter are found with one lookup.
const FAST_BITS: usize = 9;

/// What sets one method apart from the others.
#[derive(Clone, Copy)]
pub struct Window {
    /// Distance symbols: one more than the bits in the longest distance.
    pub distances: usize,
    /// Bits in the count of distance code lengths.
    pub count_bits: u32,
}

pub struct Bits<'a> {
    data: &'a [u8],
    /// The next byte to load.
    pos: usize,
    /// Loaded bits, the next one at the top.
    buf: u64,
    count: u32,
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            buf: 0,
            count: 0,
        }
    }

    /// The next 16 bits, with zeros past the end of the data.
    fn peek(&mut self) -> u32 {
        while self.count <= 56 {
            let Some(&byte) = self.data.get(self.pos) else {
                break;
            };
            self.buf |= u64::from(byte) << (56 - self.count);
            self.pos += 1;
            self.count += 8;
        }
        (self.buf >> 48) as u32
    }

    /// Use up `n` bits, at most 16, that `peek` has shown.
    fn consume(&mut self, n: u32) -> Result<(), Error> {
        self.count = self.count.checked_sub(n).ok_or(Error::BadData)?;
        self.buf <<= n;
        Ok(())
    }

    /// Read an `n`-bit number, `n` at most 16.
    pub fn take(&mut self, n: u32) -> Result<usize, Error> {
        let value = self.peek() >> (16 - n);
        self.consume(n)?;
        Ok(value as usize)
    }
}

/// A canonical Huffman code.
pub struct Code {
    /// `length << 12 | symbol` for each start of a short code; 0 for the rest.
    fast: [u16; 1 << FAST_BITS],
    /// For each length, the end of its codes, in the top bits of 17.
    end: [u32; MAX_BITS + 1],
    /// For each length, where its symbols start, less its first code.
    base: [i32; MAX_BITS + 1],
    symbols: [u16; SYMBOLS],
    /// A code with one symbol takes no bits at all.
    only: Option<u16>,
}

impl Code {
    fn single(symbol: usize, limit: usize) -> Result<Self, Error> {
        if symbol >= limit {
            return Err(Error::BadData);
        }
        Ok(Self {
            fast: [0; 1 << FAST_BITS],
            end: [0; MAX_BITS + 1],
            base: [0; MAX_BITS + 1],
            symbols: [0; SYMBOLS],
            only: Some(symbol as u16),
        })
    }

    pub fn new(lengths: &[u8]) -> Result<Self, Error> {
        let mut count = [0u32; MAX_BITS + 1];
        for &length in lengths {
            *count.get_mut(usize::from(length)).ok_or(Error::BadData)? += 1;
        }
        count[0] = 0;
        let mut code = Self::single(0, 1)?;
        code.only = None;
        let mut start = [0usize; MAX_BITS + 1];
        let (mut first, mut index) = (0u32, 0u32);
        for length in 1..=MAX_BITS {
            start[length] = index as usize;
            code.base[length] = index as i32 - (first >> (MAX_BITS - length)) as i32;
            first += count[length] << (MAX_BITS - length);
            index += count[length];
            code.end[length] = first;
        }
        // Every bit pattern must begin exactly one code.
        if first != 1 << MAX_BITS {
            return Err(Error::BadData);
        }
        for (symbol, &length) in lengths.iter().enumerate() {
            let length = usize::from(length);
            if length == 0 {
                continue;
            }
            code.symbols[start[length]] = symbol as u16;
            if length <= FAST_BITS {
                let bits = (start[length] as i32 - code.base[length]) as usize;
                let from = bits << (FAST_BITS - length);
                let entry = (length as u16) << 12 | symbol as u16;
                code.fast[from..from + (1 << (FAST_BITS - length))].fill(entry);
            }
            start[length] += 1;
        }
        Ok(code)
    }

    pub fn read(&self, bits: &mut Bits<'_>) -> Result<usize, Error> {
        if let Some(symbol) = self.only {
            return Ok(usize::from(symbol));
        }
        let next = bits.peek();
        let entry = self.fast[(next >> (MAX_BITS - FAST_BITS)) as usize];
        if entry != 0 {
            bits.consume(u32::from(entry >> 12))?;
            return Ok(usize::from(entry & 0xFFF));
        }
        let length = (FAST_BITS + 1..=MAX_BITS)
            .find(|&length| next < self.end[length])
            .ok_or(Error::BadData)?;
        bits.consume(length as u32)?;
        let index = self.base[length] + (next >> (MAX_BITS - length)) as i32;
        Ok(usize::from(self.symbols[index as usize]))
    }
}

/// Read a code whose lengths are written directly. After the third length,
/// `gap` codes have a 2-bit count of zero lengths to skip.
fn read_short_code(
    bits: &mut Bits<'_>,
    symbols: usize,
    count_bits: u32,
    gap: bool,
) -> Result<Code, Error> {
    let count = bits.take(count_bits)?;
    if count == 0 {
        return Code::single(bits.take(count_bits)?, symbols);
    }
    if count > symbols {
        return Err(Error::BadData);
    }
    let mut lengths = [0u8; LENGTH_SYMBOLS];
    let mut i = 0;
    while i < count {
        let mut length = bits.take(3)?;
        if length == 7 {
            // Longer lengths carry on in ones, ended by a zero.
            while bits.take(1)? == 1 {
                length += 1;
                if length > MAX_BITS {
                    return Err(Error::BadData);
                }
            }
        }
        lengths[i] = length as u8;
        i += 1;
        if gap && i == 3 {
            i += bits.take(2)?;
        }
    }
    Code::new(&lengths[..symbols])
}

/// Read the literal and length code, whose lengths are themselves packed.
fn read_long_code(bits: &mut Bits<'_>, packing: &Code) -> Result<Code, Error> {
    let count = bits.take(9)?;
    if count == 0 {
        return Code::single(bits.take(9)?, SYMBOLS);
    }
    if count > SYMBOLS {
        return Err(Error::BadData);
    }
    let mut lengths = [0u8; SYMBOLS];
    let mut i = 0;
    while i < count {
        i += match packing.read(bits)? {
            0 => 1,
            1 => bits.take(4)? + 3,
            2 => bits.take(9)? + 20,
            length => {
                lengths[i] = (length - 2) as u8;
                1
            }
        };
    }
    if i > SYMBOLS {
        return Err(Error::BadData);
    }
    Code::new(&lengths)
}

/// Unpack `packed` to exactly `size` bytes.
pub fn unpack(packed: &[u8], size: usize, window: Window) -> Result<Vec<u8>, Error> {
    debug_assert!(window.distances <= MAX_DISTANCES);
    let mut bits = Bits::new(packed);
    // The size is only a claim until the data bears it out.
    let mut out = Vec::with_capacity(size.min(1 << 20));
    while out.len() < size {
        let symbols = bits.take(16)?;
        if symbols == 0 {
            return Err(Error::BadData);
        }
        let packing = read_short_code(&mut bits, LENGTH_SYMBOLS, 5, true)?;
        let main = read_long_code(&mut bits, &packing)?;
        let distances = read_short_code(&mut bits, window.distances, window.count_bits, false)?;
        for _ in 0..symbols {
            if out.len() == size {
                break;
            }
            let symbol = main.read(&mut bits)?;
            if let Ok(literal) = u8::try_from(symbol) {
                out.push(literal);
                continue;
            }
            let length = symbol - 256 + 3;
            let back = match distances.read(&mut bits)? {
                0 => 1,
                n => (1 << (n - 1)) + bits.take(n as u32 - 1)? + 1,
            };
            if length > size - out.len() {
                return Err(Error::BadData);
            }
            copy(&mut out, back, length);
        }
    }
    Ok(out)
}

/// Repeat `length` bytes from `back` bytes ago. The window starts full of
/// spaces, so a match may reach back past the start of the file.
pub fn copy(out: &mut Vec<u8>, back: usize, length: usize) {
    let before = back.saturating_sub(out.len()).min(length);
    out.resize(out.len() + before, b' ');
    let length = length - before;
    if length == 0 {
        return;
    }
    let from = out.len() - back;
    if back >= length {
        out.extend_from_within(from..from + length);
    } else {
        for i in from..from + length {
            out.push(out[i]);
        }
    }
}
