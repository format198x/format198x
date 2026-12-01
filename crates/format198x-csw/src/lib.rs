//! Standalone Compressed Square Wave cassette recordings.
//!
//! CSW stores alternating signal runs in samples at a recording-specific
//! sample rate. The format has no knowledge of the consumer's playback clock.

pub use format198x_deflate as deflate;
use std::{borrow::Cow, fmt, num::NonZeroU32};

/// ASCII file signature, including its end-of-text byte.
pub const SIGNATURE: &[u8; 23] = b"Compressed Square Wave\x1a";
const V1_HEADER_LEN: usize = 0x20;
const V2_HEADER_LEN: usize = 0x34;

/// Maximum number of pulses accepted by [`decode`].
pub const DEFAULT_PULSE_LIMIT: usize = 4_000_000;

/// A supported CSW revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Version {
    V1_00,
    V1_01,
    V2_00,
}

/// An invalid or unsupported recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Signature,
    TruncatedHeader,
    TruncatedHeaderExtension,
    UnsupportedVersion { major: u8, minor: u8 },
    UnsupportedCompression(u8),
    ZeroSampleRate,
    TruncatedPulse { offset: usize },
    ZeroPulse { offset: usize },
    PulseCount { declared: u32, actual: usize },
    PulseLimit { limit: usize },
    ZrleOutputLimit { limit: usize },
    InvalidZrle,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signature => f.write_str("invalid CSW signature"),
            Self::TruncatedHeader => f.write_str("truncated CSW header"),
            Self::TruncatedHeaderExtension => f.write_str("truncated CSW header extension"),
            Self::UnsupportedVersion { major, minor } => {
                write!(f, "unsupported CSW version {major}.{minor:02}")
            }
            Self::UnsupportedCompression(kind) => write!(f, "unsupported CSW compression {kind}"),
            Self::ZeroSampleRate => f.write_str("CSW sample rate is zero"),
            Self::TruncatedPulse { offset } => write!(f, "truncated CSW pulse at byte {offset}"),
            Self::ZeroPulse { offset } => write!(f, "zero-length CSW pulse at byte {offset}"),
            Self::PulseCount { declared, actual } => {
                write!(f, "CSW header declares {declared} pulses, found {actual}")
            }
            Self::PulseLimit { limit } => write!(f, "CSW exceeds the limit of {limit} pulses"),
            Self::ZrleOutputLimit { limit } => {
                write!(f, "CSW Z-RLE payload expands beyond its {limit}-byte limit")
            }
            Self::InvalidZrle => f.write_str("invalid zlib stream in CSW Z-RLE payload"),
        }
    }
}

impl std::error::Error for Error {}

/// A validated CSW recording, borrowing the original bytes.
///
/// RLE data is borrowed directly. Z-RLE data is inflated when decoding and
/// owned by the recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording<'a> {
    bytes: &'a [u8],
    version: Version,
    sample_rate: NonZeroU32,
    initial_high: bool,
    pulse_count: usize,
    rle: Cow<'a, [u8]>,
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
    pub fn pulse_lengths(&self) -> impl Iterator<Item = NonZeroU32> + '_ {
        // Decoding has already validated every entry in this immutable slice.
        read_pulses(&self.rle, 0).map_while(Result::ok)
    }

    /// The original recording, including its header and exact RLE encoding.
    #[must_use]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

/// Validate a standalone CSW recording with [`DEFAULT_PULSE_LIMIT`].
///
/// # Errors
///
/// See [`decode_with_limit`].
pub fn decode(bytes: &[u8]) -> Result<Recording<'_>, Error> {
    decode_with_limit(bytes, DEFAULT_PULSE_LIMIT)
}

/// Validate CSW 1.00, 1.01 or 2.00 with a caller-supplied pulse limit.
///
/// A v2 file must contain exactly the declared number of pulses. Z-RLE
/// inflation is limited to five bytes per declared pulse, with no trailing
/// input. Header extension bytes are preserved in [`Recording::as_bytes`].
///
/// # Errors
///
/// Returns an error for malformed or unsupported input, a pulse count
/// mismatch, or expansion beyond the caller's limit. Pulse offsets are file
/// offsets for RLE and offsets into the inflated payload for Z-RLE.
pub fn decode_with_limit(bytes: &[u8], max_pulses: usize) -> Result<Recording<'_>, Error> {
    if !bytes.starts_with(SIGNATURE) {
        return Err(Error::Signature);
    }
    let header = bytes.get(..V1_HEADER_LEN).ok_or(Error::TruncatedHeader)?;
    let (version, rate, kind, initial_high, declared, data_offset) =
        match (header[0x17], header[0x18]) {
            (1, minor @ (0 | 1)) => (
                if minor == 0 {
                    Version::V1_00
                } else {
                    Version::V1_01
                },
                u32::from(u16::from_le_bytes([header[0x19], header[0x1a]])),
                header[0x1b],
                minor == 1 && header[0x1c] & 1 != 0,
                None,
                V1_HEADER_LEN,
            ),
            (2, 0) => {
                let header = bytes.get(..V2_HEADER_LEN).ok_or(Error::TruncatedHeader)?;
                let rate =
                    u32::from_le_bytes([header[0x19], header[0x1a], header[0x1b], header[0x1c]]);
                let count =
                    u32::from_le_bytes([header[0x1d], header[0x1e], header[0x1f], header[0x20]]);
                (
                    Version::V2_00,
                    rate,
                    header[0x21],
                    header[0x22] & 1 != 0,
                    Some(count),
                    V2_HEADER_LEN + usize::from(header[0x23]),
                )
            }
            (major, minor) => return Err(Error::UnsupportedVersion { major, minor }),
        };
    let sample_rate = NonZeroU32::new(rate).ok_or(Error::ZeroSampleRate)?;
    let payload = bytes
        .get(data_offset..)
        .ok_or(Error::TruncatedHeaderExtension)?;
    if declared.is_some_and(|count| u64::from(count) > max_pulses as u64) {
        return Err(Error::PulseLimit { limit: max_pulses });
    }
    let (rle, pulse_offset) = match (kind, declared) {
        (1, _) => (Cow::Borrowed(payload), data_offset),
        (2, Some(count)) => {
            // The pulse limit above also guarantees the declared count fits usize.
            let limit = (count as usize).saturating_mul(5);
            let options = deflate::Options::DEFAULT.max_output(limit);
            let output =
                deflate::zlib::decode_with(payload, &options).map_err(|error| match error {
                    deflate::Error::OutputLimit { .. } => Error::ZrleOutputLimit { limit },
                    _ => Error::InvalidZrle,
                })?;
            (Cow::Owned(output), 0)
        }
        (kind, _) => return Err(Error::UnsupportedCompression(kind)),
    };
    let mut pulse_count = 0;
    for pulse in read_pulses(&rle, pulse_offset) {
        pulse?;
        if pulse_count == max_pulses {
            return Err(Error::PulseLimit { limit: max_pulses });
        }
        pulse_count += 1;
    }
    if let Some(declared) = declared
        && u64::from(declared) != pulse_count as u64
    {
        return Err(Error::PulseCount {
            declared,
            actual: pulse_count,
        });
    }
    Ok(Recording {
        bytes,
        version,
        sample_rate,
        initial_high,
        pulse_count,
        rle,
    })
}

fn read_pulses(bytes: &[u8], base: usize) -> impl Iterator<Item = Result<NonZeroU32, Error>> + '_ {
    let mut offset = 0;
    std::iter::from_fn(move || {
        let start = offset;
        let short = *bytes.get(start)?;
        offset += 1;
        if let Some(length) = NonZeroU32::new(u32::from(short)) {
            return Some(Ok(length));
        }
        let Some(encoded) = bytes[offset..].first_chunk::<4>() else {
            offset = bytes.len();
            return Some(Err(Error::TruncatedPulse {
                offset: base + start,
            }));
        };
        offset += encoded.len();
        Some(
            NonZeroU32::new(u32::from_le_bytes(*encoded)).ok_or(Error::ZeroPulse {
                offset: base + start,
            }),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(minor: u8) -> [u8; V1_HEADER_LEN] {
        let mut bytes = [0; V1_HEADER_LEN];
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
        bytes[0x18] = 1;
        assert_eq!(
            decode(&bytes),
            Err(Error::UnsupportedVersion { major: 2, minor: 1 })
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
