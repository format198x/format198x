//! Runs of one byte. Simple mode uses only this, and most others use it first.

use crate::bits::Damaged;

/// Starts a run. A zero after it stands for the byte itself.
const MARK: u8 = 0x90;
/// A count that says the real one follows, in two bytes.
const LONG: u8 = 0xFF;

/// Unpacks exactly `length` bytes.
pub(crate) fn unpack(packed: &[u8], length: usize) -> Result<Vec<u8>, Damaged> {
    let mut packed = packed.iter().copied();
    let mut next = || packed.next().ok_or(Damaged);
    let mut out = Vec::with_capacity(length);
    while out.len() < length {
        let byte = next()?;
        if byte != MARK {
            out.push(byte);
            continue;
        }
        let count = next()?;
        if count == 0 {
            out.push(MARK);
            continue;
        }
        let byte = next()?;
        let count = match count {
            LONG => usize::from(u16::from_be_bytes([next()?, next()?])),
            short => usize::from(short),
        };
        if count > length - out.len() {
            return Err(Damaged);
        }
        out.resize(out.len() + count, byte);
    }
    Ok(out)
}
