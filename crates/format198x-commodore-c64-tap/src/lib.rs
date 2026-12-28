//! Commodore TAP images: read and write.
//!
//! This crate reads and writes the pulse stream stored in `.tap` images for Commodore
//! cassette-based machines. For C64 playback, the important output is the
//! sequence of pulse durations in native machine cycles.

const TAP_HEADER_SIZE: usize = 20;
const TAP_MAGIC_C64: &[u8; 12] = b"C64-TAPE-RAW";
const TAP_MAGIC_C16: &[u8; 12] = b"C16-TAPE-RAW";

/// Parsed Commodore TAP image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TapImage {
    /// TAP format revision byte.
    pub version: u8,
    /// Target machine family declared by the image.
    pub system: TapSystem,
    /// Video timing family declared by the image.
    pub video: TapVideo,
    /// Lengths in machine cycles. In versions 0 and 1 each is a whole pulse. In
    /// version 2, used for C16 and Plus/4 tapes, each is half a wave, and the
    /// first starts with the signal going from low to high. A version 1 image
    /// may start with a zero-cycle pulse, which is kept for round trips.
    pub pulses: Vec<u32>,
}

/// TAP target machine family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapSystem {
    C64,
    Vic20,
    C16,
    Pet,
    Cbm500,
    Cbm600,
    Unknown(u8),
}

/// TAP video timing family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapVideo {
    Pal,
    Ntsc,
    NtscOld,
    PalN,
    Unknown(u8),
}

/// TAP parse failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TapParseError {
    /// The file was too short to contain the fixed header.
    TooShort { expected: usize, actual: usize },

    /// The magic header was not recognised.
    InvalidMagic,

    /// The image declares a TAP revision this parser does not support.
    UnsupportedVersion { version: u8 },

    /// The declared payload length does not fit within the provided bytes.
    TruncatedPayload { declared: usize, available: usize },

    /// An extended pulse was truncated.
    TruncatedExtendedPulse,

    /// An extended pulse encoded zero cycles outside the start of a version 1 image.
    ZeroExtendedPulse,
}
impl core::fmt::Display for TapParseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooShort { expected, actual } => write!(
                f,
                "TAP image is too short: expected at least {expected} bytes, got {actual}"
            ),
            Self::InvalidMagic => write!(f, "TAP image has an unrecognised magic header"),
            Self::UnsupportedVersion { version } => write!(f, "unsupported TAP version {version}"),
            Self::TruncatedPayload {
                declared,
                available,
            } => write!(
                f,
                "TAP image declares {declared} payload bytes, but only {available} bytes are available"
            ),
            Self::TruncatedExtendedPulse => {
                write!(f, "TAP image ended in the middle of one extended pulse")
            }
            Self::ZeroExtendedPulse => {
                write!(f, "TAP image encoded an extended pulse with zero cycles")
            }
        }
    }
}

impl std::error::Error for TapParseError {}

/// Parses a Commodore TAP image into native pulse lengths.
///
/// Version 1 images can start with an extended zero-cycle pulse. The reader
/// keeps it so it can be written back unchanged.
///
/// # Errors
///
/// Returns an error if the image header or pulse stream is malformed.
pub fn parse_tap(bytes: &[u8]) -> Result<TapImage, TapParseError> {
    if bytes.len() < TAP_HEADER_SIZE {
        return Err(TapParseError::TooShort {
            expected: TAP_HEADER_SIZE,
            actual: bytes.len(),
        });
    }

    let magic = &bytes[..12];
    if magic != TAP_MAGIC_C64 && magic != TAP_MAGIC_C16 {
        return Err(TapParseError::InvalidMagic);
    }

    let version = bytes[12];
    if !matches!(version, 0..=2) {
        return Err(TapParseError::UnsupportedVersion { version });
    }

    let declared_payload_len = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let payload = &bytes[TAP_HEADER_SIZE..];
    let declared_payload_len = declared_payload_len as usize;
    if declared_payload_len > payload.len() {
        return Err(TapParseError::TruncatedPayload {
            declared: declared_payload_len,
            available: payload.len(),
        });
    }

    let payload = &payload[..declared_payload_len];
    let mut pulses = Vec::new();
    let mut index = 0;
    while index < payload.len() {
        let value = payload[index];
        index += 1;

        let pulse_cycles = if value == 0 {
            if version == 0 {
                // TAP v0 has no long-pulse encoding: a 0 byte just means the
                // pulse ran past the 255*8-cycle maximum, exact length lost.
                // Approximate with 256*8, matching VICE (`tap.c`: v0 zero →
                // `pulse_length = 256`, i.e. 256 byte-units = 2048 cycles).
                256 * 8
            } else {
                if index + 3 > payload.len() {
                    return Err(TapParseError::TruncatedExtendedPulse);
                }
                let cycles = read_le_u24(&payload[index..index + 3]);
                index += 3;
                if cycles == 0 && !(version == 1 && pulses.is_empty()) {
                    return Err(TapParseError::ZeroExtendedPulse);
                }
                cycles
            }
        } else {
            u32::from(value) * 8
        };

        pulses.push(pulse_cycles);
    }

    Ok(TapImage {
        version,
        system: TapSystem::from_header(bytes[13]),
        video: TapVideo::from_header(bytes[14]),
        pulses,
    })
}

impl TapSystem {
    const fn from_header(value: u8) -> Self {
        match value {
            0 => Self::C64,
            1 => Self::Vic20,
            2 => Self::C16,
            3 => Self::Pet,
            4 => Self::Cbm500,
            5 => Self::Cbm600,
            other => Self::Unknown(other),
        }
    }

    const fn to_header(self) -> u8 {
        match self {
            Self::C64 => 0,
            Self::Vic20 => 1,
            Self::C16 => 2,
            Self::Pet => 3,
            Self::Cbm500 => 4,
            Self::Cbm600 => 5,
            Self::Unknown(value) => value,
        }
    }
}

impl TapVideo {
    const fn from_header(value: u8) -> Self {
        match value {
            0 => Self::Pal,
            1 => Self::Ntsc,
            2 => Self::NtscOld,
            3 => Self::PalN,
            other => Self::Unknown(other),
        }
    }

    const fn to_header(self) -> u8 {
        match self {
            Self::Pal => 0,
            Self::Ntsc => 1,
            Self::NtscOld => 2,
            Self::PalN => 3,
            Self::Unknown(value) => value,
        }
    }
}

/// TAP encode failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TapEncodeError {
    /// A zero-cycle pulse is only writable at the start of a version 1 image.
    ZeroPulse {
        /// Position of the pulse in the stream.
        index: usize,
    },
    /// A pulse is longer than the 24-bit extended form can hold.
    PulseTooLong {
        /// Position of the pulse in the stream.
        index: usize,
        /// The rejected cycle count.
        cycles: u32,
    },
    /// The image's version is one the reader does not accept, so the writer
    /// would produce a file the reader rejects. Only versions 0, 1 and 2
    /// exist here.
    UnsupportedVersion {
        /// The rejected version.
        version: u8,
    },
    /// A version 0 image cannot hold this pulse exactly. Version 0 stores a
    /// pulse in one byte of 8 cycles, from 8 to 2040 cycles, and reads a zero
    /// byte as 2048 cycles; it has no extended form.
    PulseNeedsVersion1 {
        /// Position of the pulse in the stream.
        index: usize,
        /// The pulse's cycle count.
        cycles: u32,
    },
}

impl core::fmt::Display for TapEncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ZeroPulse { index } => {
                write!(
                    f,
                    "TAP pulse {index} has zero cycles, which cannot be written"
                )
            }
            Self::PulseTooLong { index, cycles } => write!(
                f,
                "TAP pulse {index} has {cycles} cycles, more than the 24-bit maximum of {MAX_PULSE_CYCLES}"
            ),
            Self::UnsupportedVersion { version } => {
                write!(
                    f,
                    "TAP version {version} cannot be written; only 0, 1 and 2 can"
                )
            }
            Self::PulseNeedsVersion1 { index, cycles } => write!(
                f,
                "TAP pulse {index} has {cycles} cycles, which version 0 cannot hold exactly; \
                 version 0 holds only multiples of 8 from 8 to 2040, and 2048"
            ),
        }
    }
}

impl std::error::Error for TapEncodeError {}

/// The longest pulse the three-byte extended form can hold.
const MAX_PULSE_CYCLES: u32 = 0x00FF_FFFF;

/// Encodes a [`TapImage`] to `.tap` bytes, in the version `image.version`
/// names. The inverse of [`parse_tap`] for the pulse stream.
///
/// A pulse that is a multiple of 8 cycles from 8 to 2040 takes one byte in
/// any version. In versions 1 and 2 every other pulse is written exactly in the
/// three-byte extended form, so no cycle count is rounded. Only version 1
/// accepts a zero-cycle pulse, as the first pulse. Version 0 has no
/// extended form: its only other pulse is 2048 cycles, written as a zero byte,
/// which is how [`parse_tap`] reads that byte back.
///
/// The signature is `C16-TAPE-RAW` when `image.system` is [`TapSystem::C16`],
/// and `C64-TAPE-RAW` for every other machine.
///
/// # Errors
///
/// Returns [`TapEncodeError::UnsupportedVersion`] for a version other than 0,
/// 1 or 2, because the reader would reject the file. It returns
/// [`TapEncodeError::ZeroPulse`] for a zero-cycle pulse outside the start of a
/// version 1 image, and [`TapEncodeError::PulseTooLong`] for one of 2^24 cycles
/// or more.
/// A version 0 image with any other pulse that one byte cannot hold exactly
/// (not a multiple of 8, or above 2040 other than 2048) gets
/// [`TapEncodeError::PulseNeedsVersion1`].
pub fn encode_tap(image: &TapImage) -> Result<Vec<u8>, TapEncodeError> {
    let version = image.version;
    if !matches!(version, 0..=2) {
        return Err(TapEncodeError::UnsupportedVersion { version });
    }
    let mut payload = Vec::with_capacity(image.pulses.len());
    for (index, &cycles) in image.pulses.iter().enumerate() {
        if cycles == 0 && !(version == 1 && index == 0) {
            return Err(TapEncodeError::ZeroPulse { index });
        }
        if cycles > MAX_PULSE_CYCLES {
            return Err(TapEncodeError::PulseTooLong { index, cycles });
        }
        match u8::try_from(cycles / 8) {
            Ok(short) if cycles % 8 == 0 && short != 0 => payload.push(short),
            // Version 0 reads a zero byte as 2048 cycles.
            _ if version == 0 && cycles == 2048 => payload.push(0x00),
            _ if version == 0 => return Err(TapEncodeError::PulseNeedsVersion1 { index, cycles }),
            _ => {
                // Extended pulse: 0x00 followed by the 24-bit cycle count.
                payload.push(0x00);
                payload.extend_from_slice(&cycles.to_le_bytes()[..3]);
            }
        }
    }

    let mut out = Vec::with_capacity(TAP_HEADER_SIZE + payload.len());
    // C16 and Plus/4 images carry their own signature; every other machine
    // shares the C64's.
    out.extend_from_slice(match image.system {
        TapSystem::C16 => TAP_MAGIC_C16,
        _ => TAP_MAGIC_C64,
    });
    out.push(version);
    out.push(image.system.to_header());
    out.push(image.video.to_header());
    out.push(0); // reserved
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&payload);
    Ok(out)
}

const fn read_le_u24(bytes: &[u8]) -> u32 {
    (bytes[0] as u32) | ((bytes[1] as u32) << 8) | ((bytes[2] as u32) << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_tap(version: u8, payload: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; TAP_HEADER_SIZE];
        bytes[..12].copy_from_slice(TAP_MAGIC_C64);
        bytes[12] = version;
        bytes[13] = 0;
        bytes[14] = 0;
        bytes[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    #[test]
    fn parses_version_zero_standard_pulses() {
        let image = parse_tap(&make_tap(0, &[0x24, 0x30])).expect("TAP should parse");

        assert_eq!(image.system, TapSystem::C64);
        assert_eq!(image.video, TapVideo::Pal);
        assert_eq!(image.pulses, vec![0x24 * 8, 0x30 * 8]);
    }

    #[test]
    fn version_2_keeps_each_half_wave() {
        let mut bytes = make_tap(2, &[0x24, 0x30, 0x00, 0x21, 0x03, 0x00]);
        bytes[..12].copy_from_slice(TAP_MAGIC_C16);
        bytes[13] = 2;
        let image = parse_tap(&bytes).expect("version 2 should parse");
        assert_eq!(image.version, 2);
        assert_eq!(image.pulses, vec![0x24 * 8, 0x30 * 8, 0x0321]);
        assert_eq!(encode_tap(&image).expect("encode"), bytes);
    }

    #[test]
    fn c16_images_keep_their_signature() {
        let mut bytes = make_tap(1, &[0x24]);
        bytes[..12].copy_from_slice(TAP_MAGIC_C16);
        bytes[13] = 2;
        let image = parse_tap(&bytes).expect("C16 TAP should parse");
        assert_eq!(image.system, TapSystem::C16);
        assert_eq!(encode_tap(&image).expect("encode"), bytes);
    }

    #[test]
    fn parses_version_zero_zero_byte_as_2048_cycles() {
        let image = parse_tap(&make_tap(0, &[0x00])).expect("TAP should parse");
        assert_eq!(image.pulses, vec![2048]);
    }

    #[test]
    fn parses_version_one_extended_pulse() {
        let image = parse_tap(&make_tap(1, &[0x00, 0x20, 0x03, 0x00])).expect("TAP should parse");
        assert_eq!(image.pulses, vec![0x0320]);
    }

    #[test]
    fn version_one_leading_zero_pulse_round_trips() {
        let mut bytes = make_tap(1, &[0, 0, 0, 0, 0x24, 0, 0x21, 0x03, 0]);
        bytes[13] = 1;
        let image = parse_tap(&bytes).expect("VIC-20 TAP with a leading zero should parse");
        assert_eq!(image.system, TapSystem::Vic20);
        assert_eq!(image.pulses, [0, 0x24 * 8, 0x0321]);
        assert_eq!(encode_tap(&image).expect("encode leading zero"), bytes);
    }

    #[test]
    fn rejects_extended_zero_outside_the_start_of_version_one() {
        assert_eq!(
            parse_tap(&make_tap(1, &[0x24, 0, 0, 0, 0])),
            Err(TapParseError::ZeroExtendedPulse)
        );
        assert_eq!(
            parse_tap(&make_tap(2, &[0, 0, 0, 0, 0x24])),
            Err(TapParseError::ZeroExtendedPulse)
        );
    }

    #[test]
    fn rejects_unknown_magic() {
        let mut bytes = make_tap(1, &[0x20]);
        bytes[0] = b'X';
        assert_eq!(parse_tap(&bytes), Err(TapParseError::InvalidMagic));
    }

    #[test]
    fn rejects_truncated_extended_pulse() {
        assert_eq!(
            parse_tap(&make_tap(1, &[0x00, 0x01, 0x02])),
            Err(TapParseError::TruncatedExtendedPulse)
        );
    }

    #[test]
    fn encode_round_trips_short_and_extended_pulses() {
        // A short pulse (fits in one byte) and a long one (needs the extended
        // form) exercise both encoder branches.
        let image = TapImage {
            version: 1,
            system: TapSystem::C64,
            video: TapVideo::Pal,
            pulses: vec![0x24 * 8, 0x0320, 0x30 * 8],
        };
        let bytes = encode_tap(&image).expect("encodes");
        let reparsed = parse_tap(&bytes).expect("encoded TAP should parse");
        assert_eq!(reparsed.system, TapSystem::C64);
        assert_eq!(reparsed.video, TapVideo::Pal);
        assert_eq!(reparsed.pulses, image.pulses);
    }

    fn image(pulses: Vec<u32>) -> TapImage {
        TapImage {
            version: 1,
            system: TapSystem::C64,
            video: TapVideo::Pal,
            pulses,
        }
    }

    #[test]
    fn encode_refuses_zero_pulses_the_reader_cannot_accept() {
        assert_eq!(
            encode_tap(&image(vec![80, 0])),
            Err(TapEncodeError::ZeroPulse { index: 1 })
        );
        assert_eq!(
            encode_tap(&image_v(2, vec![0, 80])),
            Err(TapEncodeError::ZeroPulse { index: 0 })
        );
    }

    #[test]
    fn encode_refuses_a_pulse_beyond_24_bits() {
        assert_eq!(
            encode_tap(&image(vec![1 << 24])),
            Err(TapEncodeError::PulseTooLong {
                index: 0,
                cycles: 1 << 24
            })
        );
        assert_eq!(
            encode_tap(&image(vec![u32::MAX])),
            Err(TapEncodeError::PulseTooLong {
                index: 0,
                cycles: u32::MAX
            })
        );
        assert!(
            !TapEncodeError::ZeroPulse { index: 0 }
                .to_string()
                .is_empty()
        );
        assert!(
            !TapEncodeError::PulseTooLong {
                index: 0,
                cycles: 0
            }
            .to_string()
            .is_empty()
        );
    }

    fn image_v(version: u8, pulses: Vec<u32>) -> TapImage {
        TapImage {
            version,
            ..image(pulses)
        }
    }

    #[test]
    fn encode_writes_the_version_it_is_given() {
        // The reported case: a version 0 image was written, and read back, as version 1.
        let pulses = vec![8, 0x24 * 8, 2040, 2048];
        let bytes = encode_tap(&image_v(0, pulses.clone())).expect("encodes");
        assert_eq!(bytes[12], 0);
        assert_eq!(&bytes[TAP_HEADER_SIZE..], [1, 0x24, 255, 0]);
        let back = parse_tap(&bytes).expect("reads back");
        assert_eq!(back.version, 0);
        assert_eq!(back.pulses, pulses);
        let bytes = encode_tap(&image_v(1, vec![80])).expect("encodes");
        assert_eq!(parse_tap(&bytes).expect("reads back").version, 1);
    }

    #[test]
    fn encode_refuses_a_version_the_reader_does_not_accept() {
        for version in [3, 4, 255] {
            assert_eq!(
                encode_tap(&image_v(version, vec![80])),
                Err(TapEncodeError::UnsupportedVersion { version })
            );
        }
        assert!(
            TapEncodeError::UnsupportedVersion { version: 3 }
                .to_string()
                .contains('3')
        );
    }

    #[test]
    fn encode_refuses_a_version_0_pulse_it_cannot_hold_exactly() {
        for cycles in [1, 7, 9, 2041, 2047, 2049, 4096, 0x00FF_FFFF] {
            assert_eq!(
                encode_tap(&image_v(0, vec![80, cycles])),
                Err(TapEncodeError::PulseNeedsVersion1 { index: 1, cycles }),
                "{cycles}"
            );
            // The same pulse is fine in version 1.
            let bytes = encode_tap(&image_v(1, vec![80, cycles])).expect("encodes");
            assert_eq!(parse_tap(&bytes).expect("reads back").pulses[1], cycles);
        }
        assert!(
            TapEncodeError::PulseNeedsVersion1 {
                index: 0,
                cycles: 9
            }
            .to_string()
            .contains("version 0")
        );
        // Zero and over-long pulses keep their own errors in version 0.
        assert_eq!(
            encode_tap(&image_v(0, vec![0])),
            Err(TapEncodeError::ZeroPulse { index: 0 })
        );
        assert_eq!(
            encode_tap(&image_v(0, vec![1 << 24])),
            Err(TapEncodeError::PulseTooLong {
                index: 0,
                cycles: 1 << 24
            })
        );
    }

    #[test]
    fn a_version_0_image_with_one_byte_pulses_round_trips_as_version_0() {
        let original = make_tap(0, &[0x24, 0x30, 0x00, 0xFF]);
        let image = parse_tap(&original).expect("parses");
        assert_eq!(encode_tap(&image).expect("encodes"), original);
    }

    #[test]
    fn encode_keeps_every_cycle_of_a_pulse_that_is_not_a_multiple_of_8() {
        // A short byte would round 9 down to 8; the extended form is exact.
        let pulses = vec![1, 7, 9, 2047, 2048, 0x00FF_FFFF, 8, 2040];
        let bytes = encode_tap(&image(pulses.clone())).expect("encodes");
        assert_eq!(parse_tap(&bytes).expect("reads back").pulses, pulses);
    }
}
