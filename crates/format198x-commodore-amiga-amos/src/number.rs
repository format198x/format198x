//! Decimal numbers as AMOS writes them.
//!
//! AMOS works out each digit in its own arithmetic, so its rounding errors
//! show in the text. This follows the same steps to give the same digits.
//!
//! Source: `FloatToAsc`, `F2a`, `ffp2a` and `DoubleToAsc` in AMOS Professional's `+Lib.s`,
//! and the end of `Detok` in its `+Token.s`.

/// Half of the last of 15 digits, as AMOS stores it.
const HALF: f64 = f64::from_bits(0x3CF6_849B_86A1_2B9C);

/// The most decimal places AMOS works out.
const MOST_PLACES: usize = 22;

/// A number of 0 or more in Motorola's fast floating-point format: a fraction
/// whose top bit is set, and a power of two with 64 added. Zero is all zeros.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Fast {
    exponent: u8,
    /// The fraction, in the top 24 bits.
    fraction: u32,
}

const ZERO: Fast = Fast {
    exponent: 0,
    fraction: 0,
};
const ONE: Fast = Fast {
    exponent: 0x41,
    fraction: 0x8000_0000,
};
const TWO: Fast = Fast {
    exponent: 0x42,
    fraction: 0x8000_0000,
};
const TEN: Fast = Fast {
    exponent: 0x44,
    fraction: 0xA000_0000,
};

impl Fast {
    /// A result whose exponent may be out of range, which AMOS makes zero.
    fn new(exponent: i32, fraction: u32) -> Self {
        match u8::try_from(exponent) {
            Ok(exponent @ 1..=0x7F) => Self {
                exponent,
                fraction: fraction & !0xFF,
            },
            _ => ZERO,
        }
    }

    fn digit(digit: u8) -> Self {
        let shift = digit.leading_zeros();
        if digit == 0 {
            return ZERO;
        }
        Self {
            exponent: 0x48 - u8::try_from(shift).unwrap_or(0),
            fraction: u32::from(digit) << (24 + shift),
        }
    }

    /// The whole part of a number below 16.
    fn whole(self) -> u8 {
        match self.exponent {
            exponent @ 0x41..=0x44 => {
                u8::try_from(self.fraction >> (0x60 - u32::from(exponent))).unwrap_or(0)
            }
            _ => 0,
        }
    }

    fn add(self, other: Self) -> Self {
        let (large, small) = if self.exponent >= other.exponent {
            (self, other)
        } else {
            (other, self)
        };
        let apart = u32::from(large.exponent - small.exponent);
        if apart >= 24 || small == ZERO {
            return large;
        }
        let exponent = i32::from(large.exponent);
        let (sum, carry) = (large.fraction | 0x80).overflowing_add(small.fraction >> apart);
        if carry {
            Self::new(exponent + 1, sum >> 1 | 1 << 31)
        } else {
            Self::new(exponent, sum)
        }
    }

    /// `self - other`, where `other` is not the larger.
    fn subtract(self, other: Self) -> Self {
        let apart = u32::from(self.exponent.saturating_sub(other.exponent));
        if apart >= 24 || other == ZERO {
            return self;
        }
        let round = if apart == 0 { 0 } else { 0x80 };
        let left = (self.fraction | round).wrapping_sub(other.fraction >> apart);
        let exponent = i32::from(self.exponent);
        if left >> 31 == 1 {
            return Self::new(exponent, left);
        }
        let left = left & !0xFF;
        if left == 0 {
            return ZERO;
        }
        let shift = left.leading_zeros();
        Self::new(exponent - shift.cast_signed(), left << shift)
    }

    fn multiply(self, other: Self) -> Self {
        if self == ZERO || other == ZERO {
            return ZERO;
        }
        let exponent = i32::from(self.exponent) + i32::from(other.exponent) - 0x40;
        let product = u64::from(self.fraction) * u64::from(other.fraction);
        let product = u32::try_from(product >> 32).unwrap_or(u32::MAX);
        if product >> 31 == 1 {
            return Self::new(exponent, product.wrapping_add(0x80));
        }
        let (rounded, carry) = (product + 0x40).overflowing_mul(2);
        if carry {
            Self::new(exponent, rounded >> 1 | 1 << 31)
        } else {
            Self::new(exponent - 1, rounded)
        }
    }

    /// `self / other`, 16 bits at a time as the 68000 does it. The second half
    /// divides by the top of `other` alone, so the last bits can be wrong.
    fn divide(self, other: Self) -> Self {
        if self == ZERO {
            return ZERO;
        }
        let mut exponent = i32::from(self.exponent) - i32::from(other.exponent) + 0x40;
        let mut left = self.fraction;
        let (top, bottom) = (other.fraction >> 16, other.fraction & 0xFFFF);
        if left >> 16 >= top {
            exponent += 1;
            left >>= 1;
        }
        let mut first = left / top;
        let (rest, borrow) = ((left % top) << 16).overflowing_sub(first * bottom);
        let mut rest = rest;
        if borrow {
            rest = rest.wrapping_add(other.fraction);
            first -= 1;
        }
        let second = (rest & 0xFFFF_0000) / top;
        // The 68000 leaves the number alone if the answer needs over 16 bits.
        let second = if second > 0xFFFF { 0 } else { second };
        let mut answer = first << 16 | second;
        if answer >> 31 == 0 {
            answer <<= 1;
            exponent -= 1;
        }
        Self::new(exponent, answer.wrapping_add(0x80))
    }
}

/// `number` with `places` decimal places. The digits before the point come
/// first, or a single 0.
fn digits(mut number: Fast, places: usize) -> Vec<u8> {
    let mut count = i32::try_from(places.min(MOST_PLACES) + 1).unwrap_or(0);
    // The power of ten of the first digit.
    let mut power = 0;
    if number != ZERO {
        while number < ONE {
            number = number.multiply(TEN);
            power -= 1;
        }
    }
    while number >= TEN {
        number = number.divide(TEN);
        power += 1;
    }
    count += power;
    let mut half = ONE;
    for _ in 1..count {
        half = half.divide(TEN);
    }
    number = number.add(half.divide(TWO));
    if number >= TEN {
        number = ONE;
        power += 1;
    }
    let mut text = Vec::new();
    if power < 0 {
        text.extend(b"0.");
        let zeros = power - count.min(0);
        text.extend((zeros + 1..0).map(|_| b'0'));
    }
    for at in 0..count {
        let digit = number.whole();
        text.push(b'0' + digit);
        if at == power {
            text.push(b'.');
        }
        number = number.subtract(Fast::digit(digit)).multiply(TEN);
    }
    text
}

/// The text of a single-precision number, or `None` if it is not one that AMOS
/// can store.
pub(crate) fn single(bytes: [u8; 4]) -> Option<Vec<u8>> {
    let [a, b, c, last] = bytes;
    let number = Fast {
        exponent: last & 0x7F,
        fraction: u32::from_be_bytes([a, b, c, 0]),
    };
    if bytes != [0; 4] && (number.fraction >> 31 == 0 || number.exponent == 0) {
        return None;
    }
    let mut text = Vec::new();
    if last & 0x80 != 0 {
        text.push(b'-');
    }
    text.extend(unsigned(number));
    Some(text)
}

fn unsigned(number: Fast) -> Vec<u8> {
    let first = digits(
        number,
        match number.exponent {
            0x41.. => 7,
            0x31.. => 10,
            _ => MOST_PLACES,
        },
    );
    if first.first() != Some(&b'0') {
        // With the point.
        let whole = first.iter().take_while(|&&c| c != b'.').count() + 1;
        return if whole >= 8 {
            let text = digits(number, 9 - whole.min(7));
            with_exponent(&text, 5, '+', whole - 2)
        } else {
            plain(&digits(number, (7 - whole).min(5)))
        };
    }
    let zeros = first.iter().skip(2).take_while(|&&c| c == b'0').count();
    match zeros + 1 {
        MOST_PLACES.. => plain(&digits(number, 12)),
        place @ 4.. => with_exponent(&digits(number, place + 6), 6, '-', place),
        place => plain(&digits(number, place + 6)),
    }
}

/// `text` without the zeros at its end, keeping one after the point.
fn plain(text: &[u8]) -> Vec<u8> {
    let mut text = text.to_vec();
    if !text.contains(&b'.') {
        text.push(b'.');
    }
    while text.last() == Some(&b'0') {
        text.pop();
    }
    if text.last() == Some(&b'.') {
        text.push(b'0');
    }
    text
}

/// The first digit of `text` that is not 0, up to `most` more, and a power of
/// ten. AMOS puts a space before the `E` if there is a point.
fn with_exponent(text: &[u8], most: usize, sign: char, power: usize) -> Vec<u8> {
    let all = text.iter().copied().filter(|&c| c != b'.');
    let mut all = all.skip_while(|&c| c == b'0');
    let mut number = vec![all.next().unwrap_or(b'0'), b'.'];
    number.extend(all.take(most));
    while number.last() == Some(&b'0') {
        number.pop();
    }
    if number.last() == Some(&b'.') {
        number.pop();
    } else {
        number.push(b' ');
    }
    number.extend(format!("E{sign}{power:02}").into_bytes());
    number
}

/// The text of a double-precision number: up to 15 digits, with an exponent
/// if it is 1E15 or more, or below 0.0001.
///
/// AMOS does its own arithmetic here too, but for these steps it rounds as
/// `f64` does.
pub(crate) fn double(bytes: [u8; 8]) -> Vec<u8> {
    let number = f64::from_be_bytes(bytes);
    if !number.is_finite() {
        // Infinity, or not a number: a row of signs.
        let sign = if number.is_sign_negative() {
            b'-'
        } else {
            b'+'
        };
        let mut text = vec![sign; 15];
        text.extend(b".0");
        return text;
    }
    // AMOS takes a number too small for its full precision as zero.
    let mut left = if number.is_normal() {
        number.abs()
    } else {
        0.0
    };
    // The power of ten of the first digit.
    let mut power: i32 = 0;
    if left > 0.0 {
        while left < 1.0 {
            left *= 10.0;
            power -= 1;
        }
        while left >= 10.0 {
            left /= 10.0;
            power += 1;
        }
    }
    let exponent = !(-4..15).contains(&power);
    let mut count = 15;
    left += HALF;
    if left >= 10.0 {
        left = 1.0;
        power += 1;
        if !exponent {
            count += 1;
        }
    }
    let mut text = Vec::new();
    if number.is_normal() && number < 0.0 {
        text.push(b'-');
    }
    // How many digits go before the point.
    let whole = if exponent { 1 } else { power + 1 };
    if whole <= 0 {
        text.extend(b"0.");
        text.extend((whole..0).map(|_| b'0'));
    }
    for at in 1..=count {
        let digit = (0..=9).rev().find(|&digit| f64::from(digit) <= left);
        let digit = digit.unwrap_or(0);
        text.push(b'0' + digit);
        if at == whole {
            text.push(b'.');
        }
        left = (left - f64::from(digit)) * 10.0;
    }
    while text.last() == Some(&b'0') {
        text.pop();
    }
    let point = text.last() == Some(&b'.');
    if point {
        text.pop();
    }
    if exponent {
        let sign = if power < 0 { '-' } else { '+' };
        text.extend(format!("e{sign}{:03}", power.unsigned_abs()).into_bytes());
    }
    // AMOS adds this after an exponent too: it looks for an `E`, but the
    // number has an `e`.
    if point {
        text.extend(b".0");
    }
    text
}
