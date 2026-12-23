//! Locomotive BASIC's numbers: reading them as the tokeniser does and
//! printing them as `LIST` does.
//!
//! A real is five bytes: a 32-bit mantissa, low byte first, whose top bit is
//! taken as set and holds the sign, then an exponent offset by 128. The
//! results have to match the ROM's to the last bit, so the arithmetic takes
//! the ROM's own steps, rounding where it rounds. The addresses are the
//! CPC 6128's.

/// A positive real, or zero when the exponent is zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Real {
    /// The mantissa with its top bit in place. In a zero it means nothing,
    /// but the ROM stores what its last step left there, so this does too.
    mantissa: u32,
    exponent: u8,
}

/// A result too large to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Overflow;

const fn real(mantissa: u32, exponent: u8) -> Real {
    Real { mantissa, exponent }
}

/// 10 to the powers 1 to 13 (`&30F5`).
const POWERS: [Real; 13] = [
    real(0xA000_0000, 0x84),
    real(0xC800_0000, 0x87),
    real(0xFA00_0000, 0x8A),
    real(0x9C40_0000, 0x8E),
    real(0xC350_0000, 0x91),
    real(0xF424_0000, 0x94),
    real(0x9896_8000, 0x98),
    real(0xBEBC_2000, 0x9B),
    real(0xEE6B_2800, 0x9E),
    real(0x9502_F900, 0xA2),
    real(0xBA43_B740, 0xA5),
    real(0xE8D4_A510, 0xA8),
    real(0x9184_E72A, 0xAC),
];

/// `LIST` scales a number up to at least this before printing (`&30BC`)...
const SCALED_LOW: Real = real(0xBEBC_1FF0, 0x96);
/// ...and down to less than this (`&30C1`), which leaves nine digits.
const SCALED_HIGH: Real = real(0xEE6B_27FE, 0x9E);

/// The exponent of a product or quotient (`&36AF`), from the first number's
/// and what the second adds to it. Zero means the result is too small.
fn add_exponents(first: u8, second: u8) -> Result<Option<u8>, Overflow> {
    let (sum, carry) = first.overflowing_add(second);
    match (carry, sum >= 0x80) {
        (true, true) => Err(Overflow),
        (false, false) => Ok(None),
        _ => Ok(Some(sum.wrapping_sub(0x7F))),
    }
}

/// The zero left when a number becomes too small, with its top bit back to
/// a plus sign.
const fn vanished(mantissa: u32) -> Real {
    real(mantissa & 0x7FFF_FFFF, 0)
}

/// Round a mantissa up if its next bit is set (`&37B7`).
fn round(mantissa: u32, next_bit: bool, exponent: u8) -> Result<Real, Overflow> {
    match mantissa.checked_add(u32::from(next_bit)) {
        Some(mantissa) if exponent == 0 => Ok(vanished(mantissa)),
        Some(mantissa) => Ok(real(mantissa, exponent)),
        None => match exponent.wrapping_add(1) {
            0 => Err(Overflow),
            exponent => Ok(real(0x8000_0000, exponent)),
        },
    }
}

/// `&3577`.
fn multiply(a: Real, b: Real) -> Result<Real, Overflow> {
    if a.exponent == 0 {
        return Ok(a);
    }
    let Some(mut exponent) = add_exponents(a.exponent, b.exponent - 1)? else {
        return Ok(vanished(a.mantissa));
    };
    // The ROM keeps the top 40 bits and drops the rest unrounded.
    let mut product = (u64::from(a.mantissa) * u64::from(b.mantissa)) >> 24;
    if product >> 39 == 0 {
        exponent = exponent.wrapping_sub(1);
        if exponent == 0 {
            // Too late for the ROM to put the top bit back.
            return Ok(real(a.mantissa, 0));
        }
        product <<= 1;
    }
    if exponent == 0 {
        return Err(Overflow);
    }
    round((product >> 8) as u32, product & 0x80 != 0, exponent)
}

/// `&3604`. The divisor is always a power of ten here, never zero.
fn divide(a: Real, b: Real) -> Result<Real, Overflow> {
    if a.exponent == 0 {
        return Ok(a);
    }
    let Some(mut exponent) = add_exponents(a.exponent, b.exponent.wrapping_neg())? else {
        return Ok(vanished(a.mantissa));
    };
    let divisor = u64::from(b.mantissa);
    let mut rest = u64::from(a.mantissa);
    if rest < divisor {
        exponent = exponent.wrapping_sub(1);
        rest <<= 1;
    } else if exponent == 0 {
        return Err(Overflow);
    }
    let mut quotient = 0;
    for _ in 0..32 {
        quotient <<= 1;
        if rest >= divisor {
            rest -= divisor;
            quotient |= 1;
        }
        rest <<= 1;
    }
    round(quotient, rest >= divisor, exponent)
}

/// Multiply by a power of ten (`&30C6`), at most 10 to the 13 at a time.
fn scale(mut value: Real, power: i32) -> Result<Real, Overflow> {
    let mut left = power.unsigned_abs() as usize;
    while left > 0 {
        let step = left.min(POWERS.len());
        value = if power > 0 {
            multiply(value, POWERS[step - 1])?
        } else {
            divide(value, POWERS[step - 1])?
        };
        left -= step;
    }
    Ok(value)
}

/// A whole number of up to 40 bits as a real (`&2FD1`).
fn from_whole(whole: u64) -> Result<Real, Overflow> {
    if whole == 0 {
        // The exponent it started with, in the wrong place.
        return Ok(vanished(0xA800_0000));
    }
    let shift = whole.leading_zeros() - 24;
    let bits = whole << shift;
    // `shift` is at most 39.
    round((bits >> 8) as u32, bits & 0x80 != 0, 0xA8 - shift as u8)
}

/// A decimal number as the tokeniser gathers it (`&EDBC`).
#[derive(Default)]
pub(crate) struct Decimal {
    /// Its first twelve digits, from the first that is not zero.
    whole: u64,
    /// How many digits there were, from the first that is not zero.
    digits: i32,
    /// How many digits came after the point.
    places: i32,
    /// Whether it has a point, and so cannot be stored as an integer.
    point: bool,
    /// Its exponent, if it has one.
    exponent: Option<i32>,
}

/// A number as the tokeniser stores it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Number {
    Integer(u16),
    Real([u8; 5]),
}

impl Decimal {
    pub fn digit(&mut self, digit: u8) {
        if digit != 0 || self.digits > 0 {
            if self.digits < 12 {
                self.whole = self.whole * 10 + u64::from(digit);
            }
            self.digits += 1;
        }
        if self.point {
            self.places += 1;
        }
    }

    pub fn point(&mut self) {
        self.point = true;
    }

    /// `None` is an exponent of 100 or more, which the ROM takes as 127.
    pub fn exponent(&mut self, size: Option<u16>, negative: bool) {
        let size = size.map_or(127, i32::from);
        self.exponent = Some(if negative { -size } else { size });
    }

    pub fn finish(&self) -> Result<Number, Overflow> {
        if !self.point
            && self.exponent.is_none()
            && let Ok(integer) = i16::try_from(self.whole)
        {
            // Never negative: a minus sign is not part of the number.
            return Ok(Number::Integer(integer as u16));
        }
        // The ROM holds the power in one byte, and stops at its ends.
        let extra = (self.digits - 12).max(0) - self.places;
        let power = (self.exponent.unwrap_or(0) + extra).clamp(-127, 127);
        let value = scale(from_whole(self.whole)?, power)?;
        let sign_bit = if value.exponent == 0 { 0 } else { 0x8000_0000 };
        let [a, b, c, d] = (value.mantissa & !sign_bit).to_le_bytes();
        Ok(Number::Real([a, b, c, d, value.exponent]))
    }
}

/// A stored real as `LIST` prints it (`&305F`, then `&EF5A`): to nine digits
/// at most, and with an exponent when it is too large for that, or when its
/// last digit is further than that from the point.
pub(crate) fn print(stored: [u8; 5]) -> String {
    let [a, b, c, d, exponent] = stored;
    if exponent == 0 {
        return "0".to_owned();
    }
    let sign = if d & 0x80 == 0 { "" } else { "-" };
    let mut value = real(u32::from_le_bytes([a, b, c, d | 0x80]), exponent);

    // Scale to a whole number, near enough from the exponent alone (77/256
    // is close to the logarithm of 2), then a power at a time.
    let mut power = ((i32::from(exponent) - 128) * 77).div_euclid(256) - 9;
    value = scale(value, -power).unwrap_or(value);
    while (value.exponent, value.mantissa) < (SCALED_LOW.exponent, SCALED_LOW.mantissa) {
        value = multiply(value, POWERS[0]).unwrap_or(SCALED_LOW);
        power -= 1;
    }
    while (value.exponent, value.mantissa) >= (SCALED_HIGH.exponent, SCALED_HIGH.mantissa) {
        value = divide(value, POWERS[0]).unwrap_or(SCALED_LOW);
        power += 1;
    }
    // Between the two limits, so between 10 and 2 bits are a fraction.
    let shift = 0xA0 - u32::from(value.exponent);
    let whole = (value.mantissa >> shift) + (value.mantissa >> (shift - 1) & 1);
    let mut digits = whole.to_string();

    if power < 0 {
        let all = digits.len() as i32;
        while power < 0 && digits.ends_with('0') {
            digits.pop();
            power += 1;
        }
        // It is written out if its places fit in the digits it started with.
        if power < 0 && all + power >= 0 {
            let places = power.unsigned_abs() as usize;
            let digits = format!("{digits:0>width$}", width = places + 1);
            let (whole, fraction) = digits.split_at(digits.len() - places);
            return format!("{sign}{whole}.{fraction}");
        }
    }
    if power == 0 {
        return format!("{sign}{digits}");
    }
    let exponent = digits.len() as i32 + power - 1;
    let mut digits = digits.trim_end_matches('0').to_owned();
    if digits.len() > 1 {
        digits.insert(1, '.');
    }
    format!("{sign}{digits}E{exponent:+03}")
}
