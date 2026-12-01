//! Standalone Compressed Square Wave cassette recordings.
//!
//! CSW v1 stores alternating signal runs in samples at a recording-specific
//! sample rate. The format has no knowledge of the consumer's playback clock.

use std::{fmt, num::NonZeroU32};

/// ASCII file signature, including its end-of-text byte.
pub const SIGNATURE: &[u8; 23] = b"Compressed Square Wave\x1a";
const HEADER_LEN: usize = 0x20;

/// A supported CSW revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Version {
    V1_00,
    V1_01,
}

/// An invalid or unsupported recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Signature,
    TruncatedHeader,
    UnsupportedVersion { major: u8, minor: u8 },
    UnsupportedCompression(u8),
    ZeroSampleRate,
    TruncatedPulse { offset: usize },
    ZeroPulse { offset: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signature => f.write_str("invalid CSW signature"),
            Self::TruncatedHeader => f.write_str("truncated CSW header"),
            Self::UnsupportedVersion { major, minor } => {
                write!(f, "unsupported CSW version {major}.{minor:02}")
            }
            Self::UnsupportedCompression(kind) => write!(f, "unsupported CSW compression {kind}"),
            Self::ZeroSampleRate => f.write_str("CSW sample rate is zero"),
            Self::TruncatedPulse { offset } => write!(f, "truncated CSW pulse at byte {offset}"),
            Self::ZeroPulse { offset } => write!(f, "zero-length CSW pulse at byte {offset}"),
        }
    }
}

impl std::error::Error for Error {}

/// A validated CSW recording, borrowing the original bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recording<'a> {
    bytes: &'a [u8],
    version: Version,
    sample_rate: NonZeroU32,
    initial_high: bool,
    pulse_count: usize,
}

impl<'a> Recording<'a> {
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    pub fn sample_rate(&self) -> NonZeroU32 {
        self.sample_rate
    }

    /// The level during the first pulse. Revision 1.00 defaults to low.
    #[must_use]
    pub fn initial_high(&self) -> bool {
        self.initial_high
    }

    #[must_use]
    pub fn pulse_count(&self) -> usize {
        self.pulse_count
    }

    /// Alternating run lengths in samples, starting at the initial level.
    pub fn pulse_lengths(&self) -> impl Iterator<Item = NonZeroU32> + 'a {
        // Decoding has already validated every entry in this immutable slice.
        read_pulses(self.bytes).map_while(Result::ok)
    }

    /// The original recording, including its header and exact RLE encoding.
    #[must_use]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

/// Validate a standalone CSW 1.00 or 1.01 recording without allocating.
///
/// # Errors
///
/// Returns an error for an invalid header, an unsupported version or
/// compression, a zero sample rate, or a truncated or zero-length pulse.
pub fn decode(bytes: &[u8]) -> Result<Recording<'_>, Error> {
    if !bytes.starts_with(SIGNATURE) {
        return Err(Error::Signature);
    }
    let Some(header) = bytes.get(..HEADER_LEN) else {
        return Err(Error::TruncatedHeader);
    };
    let version = match (header[0x17], header[0x18]) {
        (1, 0) => Version::V1_00,
        (1, 1) => Version::V1_01,
        (major, minor) => return Err(Error::UnsupportedVersion { major, minor }),
    };
    let rate = u16::from_le_bytes([header[0x19], header[0x1a]]);
    let sample_rate = NonZeroU32::new(u32::from(rate)).ok_or(Error::ZeroSampleRate)?;
    if header[0x1b] != 1 {
        return Err(Error::UnsupportedCompression(header[0x1b]));
    }
    let initial_high = version == Version::V1_01 && header[0x1c] & 1 != 0;
    let pulse_count = read_pulses(bytes).try_fold(0, |count, pulse| pulse.map(|_| count + 1))?;
    Ok(Recording {
        bytes,
        version,
        sample_rate,
        initial_high,
        pulse_count,
    })
}

fn read_pulses(bytes: &[u8]) -> impl Iterator<Item = Result<NonZeroU32, Error>> + '_ {
    let mut offset = HEADER_LEN;
    std::iter::from_fn(move || {
        let start = offset;
        let short = *bytes.get(start)?;
        offset += 1;
        if let Some(length) = NonZeroU32::new(u32::from(short)) {
            return Some(Ok(length));
        }
        let Some(encoded) = bytes[offset..].first_chunk::<4>() else {
            offset = bytes.len();
            return Some(Err(Error::TruncatedPulse { offset: start }));
        };
        offset += encoded.len();
        Some(
            NonZeroU32::new(u32::from_le_bytes(*encoded)).ok_or(Error::ZeroPulse { offset: start }),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(minor: u8) -> [u8; HEADER_LEN] {
        let mut bytes = [0; HEADER_LEN];
        bytes[..SIGNATURE.len()].copy_from_slice(SIGNATURE);
        bytes[0x17..0x1c].copy_from_slice(&[1, minor, 0x44, 0xac, 1]);
        bytes
    }

    #[test]
    fn validates_and_round_trips_the_complete_recording() {
        let mut bytes = header(1).to_vec();
        bytes[0x1c] = 0x81;
        bytes[0x1f] = 0xcb;
        bytes.extend_from_slice(&[1, 255, 0, 0, 1, 0, 0, 0, 255, 255, 255, 255]);
        let recording = decode(&bytes).expect("valid recording");
        assert_eq!(recording.version(), Version::V1_01);
        assert_eq!(recording.sample_rate().get(), 44_100);
        assert!(recording.initial_high());
        assert_eq!(recording.pulse_count(), 4);
        assert_eq!(
            recording
                .pulse_lengths()
                .map(NonZeroU32::get)
                .collect::<Vec<_>>(),
            [1, 255, 256, u32::MAX]
        );
        assert_eq!(recording.as_bytes(), bytes);
    }

    #[test]
    fn legacy_header_has_no_polarity_field() {
        let mut bytes = header(0);
        bytes[0x1c] = 1;
        let recording = decode(&bytes).expect("valid legacy header");
        assert_eq!(recording.version(), Version::V1_00);
        assert!(!recording.initial_high());
        assert_eq!(recording.pulse_count(), 0);
        assert_eq!(recording.pulse_lengths().next(), None);
    }

    #[test]
    fn rejects_invalid_headers() {
        assert_eq!(decode(&[]), Err(Error::Signature));
        assert_eq!(decode(SIGNATURE), Err(Error::TruncatedHeader));
        assert_eq!(
            decode(&header(2)),
            Err(Error::UnsupportedVersion { major: 1, minor: 2 })
        );
        let mut bytes = header(1);
        bytes[0x16] = 0;
        assert_eq!(decode(&bytes), Err(Error::Signature));
        bytes[0x16] = 0x1a;
        bytes[0x17] = 2;
        bytes[0x18] = 0;
        assert_eq!(
            decode(&bytes),
            Err(Error::UnsupportedVersion { major: 2, minor: 0 })
        );
        bytes[0x17] = 1;
        bytes[0x1b] = 2;
        assert_eq!(decode(&bytes), Err(Error::UnsupportedCompression(2)));
        bytes[0x1b] = 1;
        bytes[0x19..0x1b].fill(0);
        assert_eq!(decode(&bytes), Err(Error::ZeroSampleRate));
    }

    #[test]
    fn rejects_invalid_final_pulses_before_playback() {
        let mut bytes = header(1).to_vec();
        bytes.extend_from_slice(&[38, 0, 0, 0, 0]);
        assert_eq!(decode(&bytes), Err(Error::TruncatedPulse { offset: 33 }));
        bytes.push(0);
        assert_eq!(decode(&bytes), Err(Error::ZeroPulse { offset: 33 }));
    }
}
