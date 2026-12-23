use crate::layout::*;
use crate::{Error, FileSystem};

const RESERVED: u32 = 2;
const BITMAP_BITS: u32 = (BSIZE as u32 - 4) * 8;

const NOT_ONE_BITMAP: Error = Error::InvalidVolume {
    what: "expected a whole-block volume with one bitmap",
};

/// How many blocks `bytes` holds, if it holds no part block.
fn whole_blocks(bytes: &[u8]) -> Result<u32, Error> {
    if !bytes.len().is_multiple_of(BSIZE) {
        return Err(NOT_ONE_BITMAP);
    }
    u32::try_from(bytes.len() / BSIZE).map_err(|_| NOT_ONE_BITMAP)
}

/// A bounded, single-bitmap AmigaDOS block volume. Block numbers are relative
/// to this slice, and writes stay within the volume's own blocks.
pub struct VolumeWriter<'a> {
    bytes: &'a mut [u8],
    fs: FileSystem,
    intl: bool,
    blocks: u32,
    /// The block holding the free map, as the root block records it.
    bitmap: u32,
    hint: u32,
}

impl<'a> VolumeWriter<'a> {
    /// Borrow a partition whose filesystem was validated by the caller.
    /// The slice must hold whole 512-byte blocks and fit a single bitmap.
    ///
    /// The bitmap may be anywhere on the volume: the root block says where.
    ///
    /// # Errors
    ///
    /// Refuses a volume whose bitmap is marked invalid, missing or damaged,
    /// since blocks it offers as free may be in use.
    pub fn open(bytes: &'a mut [u8], fs: FileSystem, intl: bool) -> Result<Self, Error> {
        let blocks = whole_blocks(bytes)?;
        Self::open_within(bytes, blocks, fs, intl)
    }

    /// Like [`open`](Self::open), for a volume that is the first `blocks`
    /// blocks of `bytes`. What follows the volume is never written.
    ///
    /// # Errors
    ///
    /// Fails as [`open`](Self::open) does, or when `bytes` is too short.
    pub fn open_within(
        bytes: &'a mut [u8],
        blocks: u32,
        fs: FileSystem,
        intl: bool,
    ) -> Result<Self, Error> {
        let mut disk = Self::unformatted(bytes, blocks, fs, intl)?;
        let root = block(disk.bytes, disk.root());
        let invalid = |what| Err(Error::InvalidVolume { what });
        if read_u32(root, BSIZE - 200) != u32::MAX {
            return invalid("the bitmap is not marked valid");
        }
        let bitmap = read_u32(root, BSIZE - 196);
        if !(RESERVED..disk.blocks).contains(&bitmap) || bitmap == disk.root() {
            return invalid("the bitmap is outside the partition's blocks");
        }
        // Pages 2 to 25, then the extension block that would list more.
        if (1..=25).any(|page| read_u32(root, BSIZE - 196 + 4 * page) != 0) {
            return invalid("expected a volume with one bitmap");
        }
        let page = block(disk.bytes, bitmap);
        if read_u32(page, 0) != checksum(page, 0) {
            return invalid("the bitmap's checksum is wrong");
        }
        disk.bitmap = bitmap;
        Ok(disk)
    }

    /// Check the size only, and put the bitmap where [`format`](Self::format)
    /// does, just after the root.
    fn unformatted(
        bytes: &'a mut [u8],
        blocks: u32,
        fs: FileSystem,
        intl: bool,
    ) -> Result<Self, Error> {
        if !(6..=RESERVED + BITMAP_BITS).contains(&blocks) || blocks > whole_blocks(bytes)? {
            return Err(NOT_ONE_BITMAP);
        }
        let after_root = ((blocks - 1 + RESERVED) >> 1) + 1;
        Ok(Self {
            bytes,
            fs,
            intl,
            blocks,
            bitmap: after_root,
            hint: after_root,
        })
    }

    /// Clear and format a bounded partition. Reserved boot blocks contain the
    /// DOS type and otherwise zeroes. A floppy can install its own bootstrap.
    pub fn format(bytes: &'a mut [u8], label: &str, fs: FileSystem) -> Result<Self, Error> {
        let blocks = whole_blocks(bytes)?;
        Self::format_within(bytes, blocks, label, fs)
    }

    /// Like [`format`](Self::format), for a volume that is the first `blocks`
    /// blocks of `bytes`. What follows the volume is left as it was.
    ///
    /// # Errors
    ///
    /// Fails as [`format`](Self::format) does, or when `bytes` is too short.
    pub fn format_within(
        bytes: &'a mut [u8],
        blocks: u32,
        label: &str,
        fs: FileSystem,
    ) -> Result<Self, Error> {
        validate_name(label, "volume name")?;
        let mut disk = Self::unformatted(bytes, blocks, fs, false)?;
        let root = disk.root();
        let bitmap = disk.bitmap();
        disk.bytes[..blocks as usize * BSIZE].fill(0);
        disk.bytes[..4].copy_from_slice(&[b'D', b'O', b'S', fs.dos_type()]);
        {
            let b = block_mut(disk.bytes, root);
            put_u32(b, 0, T_HEADER);
            put_u32(b, 12, HT_SIZE as u32);
            put_u32(b, BSIZE - 200, u32::MAX);
            put_u32(b, BSIZE - 196, bitmap);
            put_name(b, label);
            put_u32(b, BSIZE - 4, ST_ROOT);
        }
        let bits = disk.blocks - RESERVED;
        let b = block_mut(disk.bytes, bitmap);
        for word in 0..bits.div_ceil(32) {
            let live = (bits - word * 32).min(32);
            put_u32(b, 4 + 4 * word as usize, u32::MAX >> (32 - live));
        }
        disk.set_free(root, false);
        disk.set_free(bitmap, false);
        disk.reseal();
        Ok(disk)
    }

    /// The bytes given to the writer, with anything that follows the volume.
    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }

    /// Mutable bytes for container-specific boot data and filesystem readers
    /// that also implement mutation.
    #[doc(hidden)]
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        self.bytes
    }

    /// Put back bytes saved before a change that failed.
    #[doc(hidden)]
    pub fn restore(&mut self, saved: &[u8]) {
        self.bytes.copy_from_slice(saved);
        self.hint = self.root() + 1;
    }

    /// The partition-relative root block.
    pub fn root(&self) -> u32 {
        (self.blocks - 1 + RESERVED) >> 1
    }

    fn bitmap(&self) -> u32 {
        self.bitmap
    }

    fn data_block(&self, n: u32) -> bool {
        (RESERVED..self.blocks).contains(&n) && n != self.root() && n != self.bitmap()
    }

    /// Return a formerly occupied block to the free map and erase its data.
    /// The caller unlinks any references before returning the block.
    #[doc(hidden)]
    pub fn release(&mut self, n: u32) -> Result<(), Error> {
        if !self.data_block(n) {
            return Err(Error::InvalidVolume {
                what: "cannot release a reserved or out-of-range block",
            });
        }
        self.set_free(n, true);
        block_mut(self.bytes, n).fill(0);
        self.hint = self.root() + 1;
        Ok(())
    }

    /// Find the empty slot or the last sibling. Check the complete chain
    /// before allocating so a bad pointer cannot leave a half-written entry.
    fn insertion_point(&self, parent: u32, name: &str) -> Result<(u32, usize), Error> {
        if parent != self.root() && !self.data_block(parent) {
            return Err(Error::InvalidVolume {
                what: "directory block outside the partition",
            });
        }
        let slot = 24 + 4 * name_hash(name, self.intl);
        let (mut current, mut offset) = (parent, slot);
        for _ in 0..self.blocks {
            let next = read_u32(block(self.bytes, current), offset);
            if next == 0 {
                return Ok((current, offset));
            }
            if !self.data_block(next) {
                return Err(Error::InvalidVolume {
                    what: "directory chain points outside file data blocks",
                });
            }
            (current, offset) = (next, BSIZE - 16);
        }
        Err(Error::InvalidVolume {
            what: "directory chain loops",
        })
    }

    /// Write a file header, its extension blocks and its data blocks under
    /// `parent`, and link it in. Returns the header block.
    pub fn place_file(
        &mut self,
        parent: u32,
        name: &str,
        bytes: &[u8],
        protect: u32,
    ) -> Result<u32, Error> {
        validate_name(name, "file name")?;
        let (touched, offset) = self.insertion_point(parent, name)?;
        let data_n = if bytes.is_empty() {
            0
        } else {
            bytes.len().div_ceil(self.fs.data_capacity())
        };

        // Check the whole cost before spending any of it. Allocating until the
        // disk runs out would leave a half-written file linked to nothing.
        let needed = 1 + ext_count(data_n) + data_n;
        let available = self.free_blocks();
        if needed > available as usize {
            return Err(Error::DiskFull {
                needed: u32::try_from(needed).unwrap_or(u32::MAX),
                available,
            });
        }

        // Allocated in the order the whole-disk builder has always used —
        // header, then extension blocks, then data — so that re-expressing
        // `Volume::build` over this leaves its output byte-identical.
        let hdr = self.alloc()?;
        let mut ext = Vec::with_capacity(ext_count(data_n));
        for _ in 0..ext_count(data_n) {
            ext.push(self.alloc()?);
        }
        let mut data = Vec::with_capacity(data_n);
        for _ in 0..data_n {
            data.push(self.alloc()?);
        }

        let fs = self.fs;
        let img = &mut self.bytes;
        write_file_data(img, fs, hdr, &data, bytes);
        write_file_header(
            img,
            hdr,
            &ext,
            name,
            parent,
            &data,
            bytes.len() as u32,
            protect,
        );
        put_u32(block_mut(img, touched), offset, hdr);
        self.seal(hdr);
        self.seal(touched);
        Ok(hdr)
    }

    /// Write a directory header under `parent` and link it in. Returns the
    /// header block.
    pub fn place_dir(&mut self, parent: u32, name: &str) -> Result<u32, Error> {
        validate_name(name, "path component")?;
        let (touched, offset) = self.insertion_point(parent, name)?;
        let hdr = self.alloc()?;
        let img = &mut self.bytes;
        {
            let b = block_mut(img, hdr);
            b.fill(0);
            put_u32(b, 0, T_HEADER);
            put_u32(b, 4, hdr); // own block
            put_name(b, name);
            put_u32(b, BSIZE - 12, parent);
            put_u32(b, BSIZE - 4, ST_USERDIR);
        }
        put_u32(block_mut(img, touched), offset, hdr);
        self.seal(hdr);
        self.seal(touched);
        Ok(hdr)
    }

    /// Recompute the bitmap and root checksums. Called once per public
    /// operation rather than per block, since both are disturbed by nearly
    /// everything and neither is expensive.
    pub fn reseal(&mut self) {
        self.seal_at(self.bitmap(), 0);
        self.seal(self.root());
    }

    /// Take the lowest free block, preferring the region above the root, and
    /// clear it: AmigaDOS leaves a deleted file's blocks as they were.
    ///
    /// The upper region is searched first because that is the only region the
    /// whole-disk builder ever used, so a volume that fitted there before is
    /// laid out identically now. The region below the root is what makes the
    /// rest of the disk reachable at all — the builder allocated upward from
    /// the root and never looked beneath it, which capped a volume at half its
    /// media.
    fn alloc(&mut self) -> Result<u32, Error> {
        let regions = [(self.hint, self.blocks), (RESERVED, self.root())];
        for (start, end) in regions {
            for n in start..end {
                if self.is_free(n) {
                    self.set_free(n, false);
                    block_mut(self.bytes, n).fill(0);
                    self.hint = n + 1;
                    return Ok(n);
                }
            }
        }
        Err(Error::DiskFull {
            needed: 1,
            available: self.free_blocks(),
        })
    }

    /// How many 512-byte blocks the volume has free.
    ///
    /// Read from the bitmap, so it reflects everything written and deleted so
    /// far. A file costs its data blocks plus a header, plus one extension
    /// block per 72 data blocks beyond the first 72.
    pub fn free_blocks(&self) -> u32 {
        (RESERVED..self.blocks).filter(|&n| self.is_free(n)).count() as u32
    }

    /// Whether the bitmap says block `n` is free. Blocks outside the bitmap's
    /// range — the two boot blocks — are never free.
    fn is_free(&self, n: u32) -> bool {
        if !self.data_block(n) {
            return false;
        }
        let i = (n - RESERVED) as usize;
        let bitmap = block(self.bytes, self.bitmap());
        read_u32(bitmap, 4 + 4 * (i / 32)) & (1 << (i % 32)) != 0
    }

    /// Mark block `n` free or used. A set bit means free, which is AmigaDOS's
    /// convention and the opposite of most.
    fn set_free(&mut self, n: u32, free: bool) {
        let i = (n - RESERVED) as usize;
        let bitmap_blk = self.bitmap();
        let b = block_mut(self.bytes, bitmap_blk);
        let off = 4 + 4 * (i / 32);
        let mut w = read_u32(b, off);
        if free {
            w |= 1 << (i % 32);
        } else {
            w &= !(1 << (i % 32));
        }
        put_u32(b, off, w);
    }

    // -----------------------------------------------------------------------
    // Checksums
    // -----------------------------------------------------------------------

    /// Recompute a header-style checksum (offset 20).
    fn seal(&mut self, n: u32) {
        self.seal_at(n, 20);
    }

    fn seal_at(&mut self, n: u32, off: usize) {
        let img = &mut self.bytes;
        let c = checksum(block(img, n), off);
        put_u32(block_mut(img, n), off, c);
    }
}

/// Extension blocks a file of `data_n` data blocks needs beyond its header's 72
/// pointer slots.
fn ext_count(data_n: usize) -> usize {
    data_n.saturating_sub(1) / HT_SIZE
}

/// Write a file's data blocks — any length. OFS wraps each block in a 24-byte
/// header (type/key/sequence/size/next/checksum) and chains them; FFS writes
/// raw 512-byte sectors, relying on the header/extension pointer tables for
/// order.
fn write_file_data(
    img: &mut [u8],
    fs: FileSystem,
    header_key: u32,
    data_blocks: &[u32],
    payload: &[u8],
) {
    let cap = fs.data_capacity();
    for (i, &blk) in data_blocks.iter().enumerate() {
        let start = i * cap;
        let chunk = &payload[start..(start + cap).min(payload.len())];
        match fs {
            FileSystem::Ffs => {
                block_mut(img, blk)[..chunk.len()].copy_from_slice(chunk);
            }
            FileSystem::Ofs => {
                let next = data_blocks.get(i + 1).copied().unwrap_or(0);
                let b = block_mut(img, blk);
                put_u32(b, 0, T_DATA);
                put_u32(b, 4, header_key);
                put_u32(b, 8, i as u32 + 1); // 1-based sequence
                put_u32(b, 12, chunk.len() as u32);
                put_u32(b, 16, next);
                b[24..24 + chunk.len()].copy_from_slice(chunk);
                let c = checksum(b, 20);
                put_u32(block_mut(img, blk), 20, c);
            }
        }
    }
}

/// Fill a header/ext block's data-pointer table (slots from the top down).
fn put_ptr_table(img: &mut [u8], blk: u32, ptrs: &[u32]) {
    let b = block_mut(img, blk);
    for (i, &d) in ptrs.iter().enumerate() {
        put_u32(b, 24 + 4 * (HT_SIZE - 1 - i), d);
    }
}

/// Write a file header plus any extension blocks holding its data-block
/// pointers (72 per block) — a file of any size, up to the disk. The header is
/// left unchecksummed (a directory insert may set its `hash_chain`); the ext
/// blocks, which inserts never touch, are checksummed here.
#[allow(clippy::too_many_arguments)]
fn write_file_header(
    img: &mut [u8],
    hdr: u32,
    ext: &[u32],
    name: &str,
    parent: u32,
    data_blocks: &[u32],
    byte_size: u32,
    protect: u32,
) {
    let first = &data_blocks[..data_blocks.len().min(HT_SIZE)];
    {
        let b = block_mut(img, hdr);
        put_u32(b, 0, T_HEADER);
        put_u32(b, 4, hdr); // own block number
        put_u32(b, 8, first.len() as u32); // high_seq: pointers in this block
        put_u32(b, 16, data_blocks.first().copied().unwrap_or(0)); // first_data (0 if empty)
        put_u32(b, BSIZE - 192, protect);
        put_u32(b, BSIZE - 188, byte_size);
        put_name(b, name);
        put_u32(b, BSIZE - 12, parent);
        put_u32(b, BSIZE - 8, ext.first().copied().unwrap_or(0)); // extension
        put_u32(b, BSIZE - 4, ST_FILE);
    }
    put_ptr_table(img, hdr, first);
    for (k, &e) in ext.iter().enumerate() {
        let start = HT_SIZE * (k + 1);
        let these = &data_blocks[start..(start + HT_SIZE).min(data_blocks.len())];
        {
            let b = block_mut(img, e);
            put_u32(b, 0, T_LIST);
            put_u32(b, 4, e); // own block number
            put_u32(b, 8, these.len() as u32);
            put_u32(b, BSIZE - 12, hdr); // parent: the file header
            put_u32(b, BSIZE - 8, ext.get(k + 1).copied().unwrap_or(0)); // next ext
            put_u32(b, BSIZE - 4, ST_FILE);
        }
        put_ptr_table(img, e, these);
        let c = checksum(block(img, e), 20);
        put_u32(block_mut(img, e), 20, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_must_have_whole_blocks_and_fit_one_bitmap() {
        for len in [0, 5 * BSIZE, 6 * BSIZE + 1, 4067 * BSIZE] {
            let mut bytes = vec![0x55; len];
            assert!(matches!(
                VolumeWriter::format(&mut bytes, "Boundary", FileSystem::Ffs),
                Err(Error::InvalidVolume { .. })
            ));
            assert!(bytes.iter().all(|&byte| byte == 0x55));
        }

        for (blocks, free) in [(6, 2), (4066, 4062)] {
            let mut bytes = vec![0; blocks * BSIZE];
            let writer = VolumeWriter::format(&mut bytes, "Boundary", FileSystem::Ffs)
                .expect("valid single-bitmap volume");
            assert_eq!(writer.free_blocks(), free);
        }
    }
    #[test]
    fn a_volume_within_a_longer_image_leaves_the_rest_alone() {
        const VOLUME: usize = 100;
        let mut bytes = vec![0x55; (VOLUME + 10) * BSIZE];
        let mut writer =
            VolumeWriter::format_within(&mut bytes, VOLUME as u32, "Within", FileSystem::Ofs)
                .expect("formats");
        let root = writer.root();
        // Every free block, the header's and one extension block's included.
        let data = writer.free_blocks() as usize - 2;
        writer
            .place_file(root, "full", &vec![0xAA; data * 488], 0)
            .expect("fits");
        writer.reseal();
        assert_eq!(writer.free_blocks(), 0);
        assert!(writer.place_file(root, "more", b"x", 0).is_err());
        let (volume, rest) = bytes.split_at(VOLUME * BSIZE);
        assert!(rest.iter().all(|&byte| byte == 0x55));

        // The volume is the one a slice of its own size would hold.
        let mut alone = volume.to_vec();
        let alone = VolumeWriter::open(&mut alone, FileSystem::Ofs, false).expect("opens");
        assert_eq!((alone.root(), alone.free_blocks()), (root, 0));
        let mut short = vec![0; (VOLUME - 1) * BSIZE];
        assert!(
            VolumeWriter::format_within(&mut short, VOLUME as u32, "Short", FileSystem::Ofs)
                .is_err()
        );
    }
}
