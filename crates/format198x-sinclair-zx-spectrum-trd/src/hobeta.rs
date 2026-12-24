//! The Hobeta file, which keeps one TR-DOS file outside a disk image: a
//! header of 17 bytes, then the file's sectors. See the *comp.sys.sinclair ZX
//! Spectrum FAQ: File Formats* (2 May 2000), "Hobeta". The offsets in its
//! table disagree with its field sizes; the sizes are the ones that add up to
//! 17 bytes.

/// The header of a Hobeta file. The file's sectors, whole ones, follow it.
///
/// `header` is the file's directory entry up to its number of sectors, as
/// [`Disk::add`](crate::Disk::add) takes it. A Hobeta header has the same
/// fields, but with the number of sectors in the high byte of a word and a
/// checksum of the 15 bytes before it.
#[must_use]
pub fn hobeta_header(header: &[u8; 14]) -> [u8; 17] {
    let mut hobeta = [0; 17];
    hobeta[..13].copy_from_slice(&header[..13]);
    hobeta[14] = header[13];
    let checksum = (0..).zip(&hobeta[..15]).fold(0u16, |sum, (at, byte)| {
        sum.wrapping_add(u16::from(*byte).wrapping_mul(257))
            .wrapping_add(at)
    });
    hobeta[15..].copy_from_slice(&checksum.to_le_bytes());
    hobeta
}
