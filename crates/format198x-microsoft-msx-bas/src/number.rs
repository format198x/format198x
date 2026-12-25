//! Numbers as MSX BASIC reads and prints them. It keeps a real as decimal
//! digits, two to a byte, after a byte for its size: `0x40` plus the power of
//! ten, where the digits start after the point.

/// A number BASIC cannot hold. The machine says `Overflow`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Overflow;

/// The digits of a number being read (`&H3299` in the ROM).
///
/// It starts as an integer. A point, an exponent or a value over 32767 makes
/// it single precision, and a seventh digit makes it double.
#[derive(Default)]
pub(crate) struct Decimal {
    /// The first fifteen digits, without zeros in front.
    digits: [u8; 15],
    /// How many digits there were, less any zeros in front.
    count: u8,
    /// How many came after the point.
    after_point: u8,
    pointed: bool,
    exponent: u8,
    kind: Kind,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Kind {
    #[default]
    Integer,
    Single,
    Double,
}

impl Decimal {
    /// The first six digits as a whole number, while it is an integer.
    fn value(&self) -> u32 {
        let count = usize::from(self.count).min(6);
        self.digits[..count]
            .iter()
            .fold(0, |value, digit| value * 10 + u32::from(*digit))
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|digit| *digit == 0)
    }

    pub fn digit(&mut self, digit: u8) {
        if self.pointed {
            self.after_point = self.after_point.wrapping_add(1);
        }
        if digit == 0 && self.is_zero() {
            // The count starts at the first digit that is not a zero.
            return;
        }
        if let Some(slot) = self.digits.get_mut(usize::from(self.count)) {
            *slot = digit;
        }
        self.count = self.count.wrapping_add(1);
        if self.count == 7 {
            self.kind = Kind::Double;
        } else if self.kind == Kind::Integer && self.value() > 0x7FFF {
            self.kind = Kind::Single;
        }
    }

    /// Take a point, unless there has been one.
    pub fn point(&mut self) -> bool {
        if self.pointed {
            return false;
        }
        self.pointed = true;
        if self.kind == Kind::Integer {
            self.kind = Kind::Single;
        }
        true
    }

    /// Start an exponent, after `D` for a double or `E`.
    pub fn exponent(&mut self, double: bool) {
        if double {
            self.kind = Kind::Double;
        } else if self.kind == Kind::Integer {
            self.kind = Kind::Single;
        }
    }

    pub fn exponent_digit(&mut self, digit: u8) {
        self.exponent = if self.exponent < 12 {
            self.exponent * 10 + digit
        } else {
            0x80
        };
    }

    pub fn negate_exponent(&mut self) {
        self.exponent = self.exponent.wrapping_neg();
    }

    /// Make it a double, after `#`.
    pub fn double(&mut self) {
        self.kind = Kind::Double;
    }

    /// Make it single precision, after `!`. A carry out of the first digit
    /// loses a power of ten, so `9.999995!` is 1: the ROM sets the size
    /// afterwards from the digits it read.
    pub fn single(&mut self) {
        if self.kind == Kind::Double {
            let _ = round(&mut self.digits, 6);
        }
        self.kind = Kind::Single;
    }

    /// The bytes BASIC stores. `whole` drops any fraction, after `%`.
    pub fn finish(mut self, whole: bool) -> Result<Vec<u8>, Overflow> {
        if self.kind == Kind::Integer {
            return Ok(integer(self.value() as u16));
        }
        let mut size = 0;
        if !self.is_zero() {
            size = self
                .count
                .wrapping_sub(self.after_point)
                .wrapping_add(self.exponent)
                .wrapping_add(0x40);
            if size >= 0x80 {
                return Err(Overflow);
            }
        }
        if self.kind == Kind::Double && round(&mut self.digits, 14) {
            size += 1;
            if size >= 0x80 {
                return Err(Overflow);
            }
        }
        if whole {
            return self.truncated(size);
        }
        let (token, digits) = match self.kind {
            Kind::Double => (0x1F, 14),
            _ => (0x1D, 6),
        };
        let mut bytes = vec![token, size];
        bytes.extend(self.digits[..digits].chunks(2).map(|d| d[0] << 4 | d[1]));
        Ok(bytes)
    }

    fn truncated(&self, size: u8) -> Result<Vec<u8>, Overflow> {
        let places = usize::from(size.saturating_sub(0x40));
        if places > 5 {
            return Err(Overflow);
        }
        let value = self.digits[..places]
            .iter()
            .fold(0, |value, digit| value * 10 + u32::from(*digit));
        match u16::try_from(value) {
            Ok(value) if value <= 0x7FFF => Ok(integer(value)),
            _ => Err(Overflow),
        }
    }
}

/// Round to `keep` digits, a half going up. Whether it carried out of the
/// first digit, which leaves a 1 there.
fn round(digits: &mut [u8; 15], keep: usize) -> bool {
    let up = digits[keep] >= 5;
    digits[keep..].fill(0);
    if !up {
        return false;
    }
    for digit in digits[..keep].iter_mut().rev() {
        if *digit < 9 {
            *digit += 1;
            return false;
        }
        *digit = 0;
    }
    digits[0] = 1;
    true
}

/// How BASIC stores a whole number, in as few bytes as it can.
fn integer(value: u16) -> Vec<u8> {
    match value.to_le_bytes() {
        [low @ 0..=9, 0] => vec![0x11 + low],
        [low, 0] => vec![0x0F, low],
        [low, high] => vec![0x1C, low, high],
    }
}

/// A stored real as LIST prints it (`&H34A1`), with the `!` or `#` that keeps
/// its type when it is typed in again. `bytes` is its size, then its digits.
pub(crate) fn listed(bytes: &[u8]) -> String {
    let double = bytes.len() > 4;
    let mut digits: String = bytes[1..]
        .iter()
        .flat_map(|pair| [pair >> 4, pair & 15])
        .map(|digit| char::from(b'0' + digit))
        .collect();
    if bytes[0] == 0 {
        return if double { "0#" } else { "0!" }.to_owned();
    }
    digits.truncate(digits.trim_end_matches('0').len());
    let sign = if bytes[0] >= 0x80 { "-" } else { "" };
    let power = i32::from(bytes[0] & 0x7F) - 0x40;
    let point = |digits: &mut String, at: usize| {
        while digits.len() < at {
            digits.push('0');
        }
        if digits.len() > at {
            digits.insert(at, '.');
        }
    };
    if !(-1..=14).contains(&power) {
        point(&mut digits, 1);
        let power = power - 1;
        let mark = if power < 0 { '-' } else { '+' };
        return format!("{sign}{digits}E{mark}{:02}", power.abs());
    }
    if power < 0 {
        digits.insert(0, '0');
    }
    point(&mut digits, power.max(0) as usize);
    let suffix = match double {
        true => "#",
        false if digits.contains('.') => "",
        false => "!",
    };
    format!("{sign}{digits}{suffix}")
}
