use crate::error::Error;
use crate::fs::FileSystem;
use crate::geometry::Geometry;
use crate::image::{Image, ImageMut};
use crate::layout::*;
use crate::read::Disk;
use format198x_commodore_amiga_dos::{VolumeWriter, split_path};

/// A writable AmigaDOS volume — the layer that changes a disk that already
/// exists, rather than building one from nothing.
///
/// [`Volume`](crate::Volume) is a builder: it produces a whole image and cannot
/// touch one afterwards. An emulator writing a save file, an authoring tool
/// replacing a single asset, or a learner dropping a binary onto a working disk
/// all need this instead.
///
/// Every operation allocates or frees blocks in the volume bitmap, splices the
/// directory hash chain, and recomputes each checksum it disturbs — the root,
/// the headers, the bitmap, and for OFS the per-block data checksums that FFS
/// does not carry.
///
/// ```
/// use format198x_commodore_amiga_adf::{DiskMut, FileSystem, Volume};
/// let mut img = Volume::new("Save", FileSystem::Ofs).build().unwrap();
///
/// let mut disk = DiskMut::open(&mut img).unwrap();
/// disk.create_dir("saves").unwrap();
/// disk.write_file("saves/game.sav", b"level 3").unwrap();
/// assert_eq!(disk.as_disk().read("saves/game.sav").unwrap(), b"level 3");
///
/// disk.write_file("saves/game.sav", b"level 4").unwrap(); // replaces in place
/// disk.delete("saves/game.sav").unwrap();
/// assert!(disk.as_disk().read("saves/game.sav").is_err());
/// disk.as_disk().verify().unwrap();
/// ```
pub struct DiskMut<'a> {
    writer: VolumeWriter<'a>,
    geometry: Geometry,
    fs: FileSystem,
    /// International mode (`DOS\2`/`DOS\3`), which changes how names hash.
    intl: bool,
}

impl<'a> DiskMut<'a> {
    /// Open an existing ADF image for modification.
    ///
    /// # Errors
    ///
    /// Fails as [`Disk::open`] does, and refuses a disk whose bitmap is marked
    /// invalid, missing or damaged. Blocks such a bitmap offers as free may be
    /// in use, so a write could destroy another file.
    pub fn open(bytes: &'a mut [u8]) -> Result<Self, Error> {
        let disk = Disk::from_image(Image::open(bytes)?)?;
        let (geometry, fs, intl) = (disk.geometry(), disk.filesystem(), disk.is_international());
        let blocks = disk.blocks();
        let writer = VolumeWriter::open_within(bytes, blocks, fs.into(), intl)?;
        Ok(Self {
            writer,
            geometry,
            fs,
            intl,
        })
    }

    /// Format `bytes` as an empty volume and open it — boot block, root block
    /// and bitmap, and nothing else. Cylinders past the 80 AmigaDOS mounts keep
    /// what they held.
    ///
    /// `bytes` must already be the right length for a geometry this crate
    /// knows; [`ImageMut::blank`] produces one.
    ///
    /// ```
    /// use format198x_commodore_amiga_adf::{DiskMut, FileSystem, HD, ImageMut};
    /// let mut bytes = ImageMut::blank(HD);
    /// let mut disk = DiskMut::format(&mut bytes, "Blank", FileSystem::Ffs, false).unwrap();
    /// disk.write_file("readme", b"hello\n").unwrap();
    /// assert_eq!(disk.as_disk().label(), "Blank");
    /// ```
    pub fn format(
        bytes: &'a mut [u8],
        label: &str,
        fs: FileSystem,
        bootable: bool,
    ) -> Result<Self, Error> {
        validate_name(label, "volume name")?;
        let geometry = ImageMut::open(bytes)?.geometry();
        let blocks = geometry.volume().blocks();
        let mut writer = VolumeWriter::format_within(bytes, blocks, label, fs.into())?;
        write_boot_block(writer.bytes_mut(), fs, bootable);
        Ok(Self {
            writer,
            geometry,
            fs,
            intl: false,
        })
    }

    pub(crate) fn writer(&mut self) -> &mut VolumeWriter<'a> {
        &mut self.writer
    }

    /// A read-only view of the volume — `list`, `read`, `verify`, and the raw
    /// [`Image`] beneath.
    pub fn as_disk(&self) -> Disk<'_> {
        Disk::from_image(Image::with_geometry(self.writer.bytes(), self.geometry))
            .unwrap_or_else(|_| unreachable!("a DiskMut is a valid volume by construction"))
    }

    /// The media's geometry.
    pub fn geometry(&self) -> Geometry {
        self.geometry
    }

    /// The volume's filesystem.
    pub fn filesystem(&self) -> FileSystem {
        self.fs
    }

    /// Write `bytes` to `path`, replacing whatever is there and creating any
    /// missing directories along the way.
    ///
    /// Replacing frees the old file's blocks before allocating the new one's,
    /// so rewriting a file with one the same size or smaller always fits.
    ///
    /// A replaced file is a new file. The old one's comment and date are lost,
    /// and its protection bits go back to a normal readable, executable file;
    /// [`write_file_with_protection`](DiskMut::write_file_with_protection)
    /// sets them. Other files on the disk are not touched.
    ///
    /// # Errors
    ///
    /// Fails when the name is not one this crate writes, the path runs through
    /// a file, the disk is full or its structure is damaged. The disk is then
    /// left as it was, with any old file still in place.
    pub fn write_file(&mut self, path: &str, bytes: &[u8]) -> Result<(), Error> {
        self.write_file_with_protection(path, bytes, EXE_PROTECT)
    }

    /// Like [`write_file`](DiskMut::write_file), with explicit AmigaDOS
    /// protection bits (active-low RWED; see the crate docs). Replacing a file
    /// still loses its comment and date.
    pub fn write_file_with_protection(
        &mut self,
        path: &str,
        bytes: &[u8],
        protect: u32,
    ) -> Result<(), Error> {
        self.all_or_nothing(|disk| disk.replace(path, bytes, protect))
    }

    /// Run `change`, and put every byte back if it fails part way.
    fn all_or_nothing(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let saved = self.writer.bytes().to_vec();
        let result = change(self);
        if result.is_err() {
            self.writer.restore(&saved);
        }
        result
    }

    fn replace(&mut self, path: &str, bytes: &[u8], protect: u32) -> Result<(), Error> {
        let (parent, leaf) = self.parent_of(path, true)?;
        if let Some(existing) = self.as_disk().lookup(parent, &leaf)? {
            if read_u32(self.as_disk().cblock(existing)?, BSIZE - 4) != ST_FILE {
                return Err(Error::BadPath {
                    path: path.to_owned(),
                    reason: "is a directory, not a file",
                });
            }
            self.unlink(parent, &leaf)?;
            self.release(existing)?;
        }
        self.writer.place_file(parent, &leaf, bytes, protect)?;
        self.writer.reseal();
        Ok(())
    }

    /// Create a directory at `path`, and any missing directories above it.
    /// Succeeds quietly if it is already there; errors if a file holds the name.
    /// A failure leaves the disk as it was.
    pub fn create_dir(&mut self, path: &str) -> Result<(), Error> {
        self.all_or_nothing(|disk| disk.make_dirs(path))
    }

    fn make_dirs(&mut self, path: &str) -> Result<(), Error> {
        let parts = split_path(path)?;
        let mut parent = self.geometry().root_block();
        for name in &parts {
            parent = self.dir_child(parent, name, path)?;
        }
        self.writer.reseal();
        Ok(())
    }

    /// Remove the file or directory at `path`, freeing every block it held.
    ///
    /// A directory must be empty; removing one with children would orphan them,
    /// and silently leaking blocks is worse than refusing. A failure leaves the
    /// disk as it was.
    pub fn delete(&mut self, path: &str) -> Result<(), Error> {
        self.all_or_nothing(|disk| disk.remove(path))
    }

    fn remove(&mut self, path: &str) -> Result<(), Error> {
        let (parent, leaf) = self.parent_of(path, false)?;
        let Some(hdr) = self.as_disk().lookup(parent, &leaf)? else {
            return Err(Error::NotFound {
                path: path.to_owned(),
            });
        };
        if read_u32(self.as_disk().cblock(hdr)?, BSIZE - 4) == ST_USERDIR
            && !self.as_disk().list(path)?.is_empty()
        {
            return Err(Error::BadPath {
                path: path.to_owned(),
                reason: "directory is not empty",
            });
        }
        self.unlink(parent, &leaf)?;
        self.release(hdr)?;
        self.writer.reseal();
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Paths
    // -----------------------------------------------------------------------

    /// Split `path` into the block of its parent directory and its last
    /// component, optionally creating the directories above it.
    fn parent_of(&mut self, path: &str, create: bool) -> Result<(u32, String), Error> {
        let parts = split_path(path)?;
        let (dirs, leaf) = parts.split_at(parts.len() - 1);
        let mut parent = self.geometry().root_block();
        for name in dirs {
            parent = if create {
                self.dir_child(parent, name, path)?
            } else {
                match self.as_disk().lookup(parent, name)? {
                    Some(blk) => blk,
                    None => {
                        return Err(Error::NotFound {
                            path: path.to_owned(),
                        });
                    }
                }
            };
        }
        Ok((parent, leaf[0].clone()))
    }

    /// The block of `name` under `parent`, creating the directory if it is not
    /// there. Errors if a file holds the name.
    fn dir_child(&mut self, parent: u32, name: &str, path: &str) -> Result<u32, Error> {
        if let Some(blk) = self.as_disk().lookup(parent, name)? {
            return if read_u32(self.as_disk().cblock(blk)?, BSIZE - 4) == ST_USERDIR {
                Ok(blk)
            } else {
                Err(Error::BadPath {
                    path: path.to_owned(),
                    reason: "a path component is a file, not a directory",
                })
            };
        }
        Ok(self.writer.place_dir(parent, name)?)
    }

    /// Take `child` out of `parent`'s hash table, mending the sibling chain
    /// around it, and clear the removed header's own chain pointer.
    fn unlink(&mut self, parent: u32, name: &str) -> Result<u32, Error> {
        let slot = 24 + 4 * name_hash(name, self.intl);
        let disk = self.as_disk();
        let head = read_u32(disk.cblock(parent)?, slot);

        let mut prev = None;
        let mut cur = head;
        let mut guard = 0;
        let hdr = loop {
            if cur == 0 {
                return Err(Error::NotFound {
                    path: name.to_owned(),
                });
            }
            if name_eq(&disk.entry_name(cur)?, name, self.intl) {
                break cur;
            }
            prev = Some(cur);
            cur = read_u32(disk.cblock(cur)?, BSIZE - 16);
            guard += 1;
            if guard > self.geometry().volume().blocks() {
                return Err(Error::Corrupt {
                    what: "hash chain loop",
                });
            }
        };
        let next = read_u32(self.as_disk().cblock(hdr)?, BSIZE - 16);

        let img = self.writer.bytes_mut();
        match prev {
            None => put_u32(block_mut(img, parent), slot, next),
            Some(p) => put_u32(block_mut(img, p), BSIZE - 16, next),
        }
        put_u32(block_mut(img, hdr), BSIZE - 16, 0);
        let changed = block_mut(img, prev.unwrap_or(parent));
        let c = checksum(changed, 20);
        put_u32(changed, 20, c);
        Ok(hdr)
    }

    /// Free every block an unlinked entry held — its data, its extension
    /// chain, and the header itself.
    fn release(&mut self, hdr: u32) -> Result<(), Error> {
        let secondary = read_u32(self.as_disk().cblock(hdr)?, BSIZE - 4);
        if secondary == ST_FILE {
            let disk = self.as_disk();
            let data = disk.data_blocks(hdr)?;
            let mut ext = Vec::new();
            let mut e = read_u32(disk.cblock(hdr)?, BSIZE - 8);
            let mut guard = 0;
            while e != 0 {
                ext.push(e);
                e = read_u32(disk.cblock(e)?, BSIZE - 8);
                guard += 1;
                if guard > self.geometry().volume().blocks() {
                    return Err(Error::Corrupt {
                        what: "extension chain loop",
                    });
                }
            }
            for blk in data.into_iter().chain(ext) {
                self.writer.release(blk)?;
            }
        }
        self.writer.release(hdr)?;
        Ok(())
    }

    /// How many 512-byte blocks the volume has free.
    pub fn free_blocks(&self) -> u32 {
        self.writer.free_blocks()
    }
}
