//! The Heavy modes' codes: two sets of Huffman codes, sent with the tracks that need new
//! ones. They follow LHA, which packs counts, bytes and distances the same way.

use crate::bits::{Bits, Damaged};

/// 256 bytes, and counts from 3 to 256.
const SYMBOLS: usize = 510;
/// The longest code a length field can describe.
const LONGEST: usize = 31;

pub(crate) struct Heavy {
    symbols: Option<Codes>,
    distances: Option<Codes>,
    /// Kept for the code that repeats it, even from one track to the next.
    last_distance: u16,
}

impl Heavy {
    pub(crate) fn new() -> Self {
        Self {
            symbols: None,
            distances: None,
            last_distance: 0,
        }
    }

    pub(crate) fn read(&mut self, bits: &mut Bits<'_>, heavy_2: bool) -> Result<(), Damaged> {
        self.symbols = Some(Codes::read(bits, SYMBOLS, 9, 5)?);
        self.distances = Some(Codes::read(bits, distance_codes(heavy_2), 5, 4)?);
        Ok(())
    }

    /// A byte, or a count with 253 added.
    pub(crate) fn symbol(&self, bits: &mut Bits<'_>) -> Result<u16, Damaged> {
        self.symbols.as_ref().ok_or(Damaged)?.decode(bits)
    }

    pub(crate) fn distance(&mut self, bits: &mut Bits<'_>, heavy_2: bool) -> Result<u16, Damaged> {
        let length = self.distances.as_ref().ok_or(Damaged)?.decode(bits)?;
        let repeat = distance_codes(heavy_2) as u16 - 1;
        // A code gives the distance's length in bits. Its top bit is always 1, so isn't sent.
        if length == 0 {
            self.last_distance = 0;
        } else if length != repeat {
            let low = length as u8 - 1;
            self.last_distance = 1 << low | bits.bits(low)?;
        }
        Ok(self.last_distance)
    }
}

/// One for each length of distance, and one to repeat the last.
fn distance_codes(heavy_2: bool) -> usize {
    if heavy_2 { 15 } else { 14 }
}

enum Codes {
    /// One symbol, which takes no bits.
    Only(u16),
    Table {
        /// How many codes there are of each length.
        counts: [u16; LONGEST + 1],
        /// The symbols that have codes, in the order of their codes.
        symbols: Vec<u16>,
    },
}

impl Codes {
    /// Reads how many lengths there are, then each length, in fields of these widths.
    fn read(
        bits: &mut Bits<'_>,
        most: usize,
        number_width: u8,
        length_width: u8,
    ) -> Result<Self, Damaged> {
        let number = usize::from(bits.bits(number_width)?);
        if number == 0 {
            let only = bits.bits(number_width)?;
            return if usize::from(only) < most {
                Ok(Self::Only(only))
            } else {
                Err(Damaged)
            };
        }
        if number > most {
            return Err(Damaged);
        }
        let mut lengths = Vec::with_capacity(number);
        for _ in 0..number {
            lengths.push(usize::from(bits.bits(length_width)?));
        }
        let mut counts = [0; LONGEST + 1];
        let mut symbols = Vec::new();
        let mut space = 0_u64;
        for (length, count) in counts.iter_mut().enumerate().skip(1) {
            for (symbol, _) in lengths.iter().enumerate().filter(|(_, l)| **l == length) {
                *count += 1;
                symbols.push(symbol as u16);
                space += 1 << (LONGEST - length);
            }
        }
        // Every pattern of bits must be the start of a code, and only one.
        if space != 1 << LONGEST {
            return Err(Damaged);
        }
        Ok(Self::Table { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits<'_>) -> Result<u16, Damaged> {
        let (counts, symbols) = match self {
            Self::Only(symbol) => return Ok(*symbol),
            Self::Table { counts, symbols } => (counts, symbols),
        };
        // `code` counts from the first code of its length, which is at `start` in the list.
        let (mut code, mut start) = (0, 0);
        for &count in &counts[1..] {
            let count = usize::from(count);
            code = code << 1 | usize::from(bits.bit()?);
            if code < count {
                return symbols.get(start + code).copied().ok_or(Damaged);
            }
            code -= count;
            start += count;
        }
        Err(Damaged)
    }
}
