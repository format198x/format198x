//! Packed data, read a bit at a time from the top of each byte.

/// The data ended, or can't be what DMS wrote.
pub(crate) struct Damaged;

pub(crate) struct Bits<'a> {
    data: &'a [u8],
    /// The next bit, counted from the start of the data.
    next: usize,
}

impl<'a> Bits<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data, next: 0 }
    }

    pub(crate) fn bit(&mut self) -> Result<u16, Damaged> {
        let byte = self.data.get(self.next / 8).ok_or(Damaged)?;
        let bit = byte >> (7 - self.next % 8) & 1;
        self.next += 1;
        Ok(u16::from(bit))
    }

    /// Up to 16 bits, the first of them the highest.
    pub(crate) fn bits(&mut self, count: u8) -> Result<u16, Damaged> {
        (0..count).try_fold(0, |value, _| Ok(value << 1 | self.bit()?))
    }

    pub(crate) fn byte(&mut self) -> Result<u8, Damaged> {
        Ok(self.bits(8)? as u8)
    }
}
