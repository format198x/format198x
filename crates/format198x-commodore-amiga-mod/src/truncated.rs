//! Modules whose sample data runs past the end of the file.
//!
//! Real collections hold modules cut short in transit: the header and
//! patterns are whole, but the last sample, or the last few, stop before
//! their declared length. ProTracker-family players such as OpenMPT and xmp
//! load them and play what is there. [`decode`](crate::decode) refuses them,
//! because the file no longer matches its own header. [`decode_truncated`]
//! reads them as the players do and returns a [`Truncation`] saying what is
//! missing, so nothing is silently repaired. [`encode_truncated`] writes the
//! same short file back, byte for byte.

use crate::error::{DecodeError, EncodeError};
use crate::parse::{looks_like_pattern_data, read_header, read_patterns};
use crate::write::encode_with_lengths;
use crate::{MAGIC_OFFSET, Module, NUM_SAMPLES, ROWS_PER_PATTERN};

const PATTERN_LEN: usize = ROWS_PER_PATTERN * crate::CHANNELS * 4;

/// What [`decode_truncated`] found missing.
///
/// Each sample's declared length, from its header, is kept because the
/// decoded [`Sample::data`](crate::Sample::data) of a cut sample is shorter
/// than it. [`encode_truncated`] writes these lengths back.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Truncation {
    declared_words: [u16; NUM_SAMPLES],
    missing_bytes: usize,
}

impl Truncation {
    /// Each sample's length in 16-bit words, as its header declares it.
    pub fn declared_words(&self) -> &[u16; NUM_SAMPLES] {
        &self.declared_words
    }

    /// How many bytes of sample data the file is short by. Zero when nothing
    /// was cut.
    pub fn missing_bytes(&self) -> usize {
        self.missing_bytes
    }

    /// Whether any sample data is missing.
    pub fn is_truncated(&self) -> bool {
        self.missing_bytes > 0
    }
}

/// Decode a module, accepting one whose sample data runs past the end of the
/// file.
///
/// A module [`decode`](crate::decode) accepts comes back unchanged, with a
/// [`Truncation`] that reports nothing missing. Otherwise, when the header
/// and every pattern are present but the sample data stops short, each
/// sample keeps the bytes that are there, and the [`Truncation`] records
/// each declared length and the number of bytes missing.
///
/// A file cut short of its sample data cannot be measured by its own size,
/// which is how [`decode`](crate::decode) counts patterns, so the order
/// table has to say. ProTracker 2.3F's `mt_init` takes the highest pattern
/// number in all 128 entries, plus one, as do faithful ports such as
/// pt2-clone. But real files leave junk in the entries the song never plays
/// (one implied 233 patterns where 9 were stored), and taking it at face
/// value reads every sample from the wrong place. So the entries the song
/// plays set the minimum, since those patterns must exist, and ProTracker's
/// count is only an upper limit: each further 1024-byte block counts as a
/// pattern only while it reads as pattern data, the same test
/// [`decode`](crate::decode) applies when the file size and the order table
/// disagree. Like that test, it cannot tell a block of zero samples from an
/// empty pattern.
///
/// # Errors
///
/// Whatever [`decode`](crate::decode) returns, for a file that is not short
/// of sample data, or one cut short of its patterns.
pub fn decode_truncated(bytes: &[u8]) -> Result<(Module, Truncation), DecodeError> {
    let refusal = match crate::decode(bytes) {
        Ok(module) => {
            let declared_words = core::array::from_fn(|i| {
                u16::try_from(module.samples[i].data.len() / 2).unwrap_or(u16::MAX)
            });
            let truncation = Truncation {
                declared_words,
                missing_bytes: 0,
            };
            return Ok((module, truncation));
        }
        Err(refusal) => refusal,
    };

    let header = read_header(bytes)?;
    let patterns_offset = MAGIC_OFFSET + 4;
    let mut pattern_count = header.played_patterns();
    if bytes.len() < patterns_offset + pattern_count * PATTERN_LEN {
        return Err(DecodeError::Truncated {
            what: "pattern data",
        });
    }
    while pattern_count < header.order_table_patterns() {
        let start = patterns_offset + pattern_count * PATTERN_LEN;
        match bytes.get(start..start + PATTERN_LEN) {
            Some(block) if looks_like_pattern_data(block) => pattern_count += 1,
            _ => break,
        }
    }
    let patterns_end = patterns_offset + pattern_count * PATTERN_LEN;
    let declared = header.declared_lengths();
    let declared_total: usize = declared.iter().sum();
    if bytes.len() - patterns_end >= declared_total {
        // Every sample is whole, so this file is not short of sample data;
        // whatever `decode` objected to stands.
        return Err(refusal);
    }

    let mut cursor = patterns_end;
    let samples = core::array::from_fn(|i| {
        let end = (cursor + declared[i]).min(bytes.len());
        let sample = header.sample(i, &bytes[cursor..end]);
        cursor = end;
        sample
    });
    let truncation = Truncation {
        // Each came from a 16-bit header field, so it fits.
        declared_words: core::array::from_fn(|i| (declared[i] / 2) as u16),
        missing_bytes: patterns_end + declared_total - bytes.len(),
    };
    let module = Module {
        title_bytes: header.title_bytes,
        samples,
        song_length: header.song_length,
        order_table: header.order_table,
        restart: header.restart,
        magic: header.magic,
        patterns: read_patterns(bytes, pattern_count),
        trailing: Vec::new(),
    };
    Ok((module, truncation))
}

/// Encode a module [`decode_truncated`] read, writing each sample's declared
/// length from `truncation` rather than from its data, so a truncated file
/// comes back byte for byte.
///
/// # Errors
///
/// What [`encode`](crate::encode) returns, except that a sample's data may
/// have an odd length or be shorter than its declared length.
/// [`EncodeError::SampleDataInvalid`] if a sample's data is longer than
/// its declared length.
pub fn encode_truncated(module: &Module, truncation: &Truncation) -> Result<Vec<u8>, EncodeError> {
    encode_with_lengths(module, |index, sample| {
        let words = truncation.declared_words[index];
        (sample.data.len() <= usize::from(words) * 2).then_some(words)
    })
}
