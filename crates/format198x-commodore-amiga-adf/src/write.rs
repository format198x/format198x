use crate::error::Error;
use crate::fs::FileSystem;
use crate::geometry::{DD, Geometry};
use crate::image::ImageMut;
use crate::layout::{EXE_PROTECT, latin1, validate_name};
use crate::mutate::DiskMut;
use format198x_commodore_amiga_dos::VolumeTree;

/// Master `exe` (a KS1.x hunk executable) into a bootable OFS DD `.adf` — the
/// bare A500/KS1.3 shape. Convenience for [`master_fs`] with
/// [`FileSystem::Ofs`].
pub fn master(exe: &[u8], name: &str, volume: &str) -> Result<Vec<u8>, Error> {
    master_fs(exe, name, volume, FileSystem::Ofs)
}

/// Master `exe` (a KS1.x hunk executable) into a bootable DD `.adf` that runs
/// it, on the chosen [`FileSystem`](crate::FileSystem). `name` is the file's on-disk name and the
/// `startup-sequence` command; `volume` is the disk label. Returns the
/// 901,120-byte image. (FFS boots on KS2.0+ only — see [`FileSystem`](crate::FileSystem).)
///
/// A convenience over [`Volume`] for the one-executable bootable disk; use
/// `Volume` directly for arbitrary file/directory trees.
pub fn master_fs(exe: &[u8], name: &str, volume: &str, fs: FileSystem) -> Result<Vec<u8>, Error> {
    validate_name(name, "file name")?;
    let mut vol = Volume::new(volume, fs);
    // `s/startup-sequence` is added before the executable so the block layout
    // matches the historical single-exe master exactly — byte-stable output.
    // AmigaDOS reads the script as ISO-8859-1, as it does the name on disk.
    let mut script = latin1(name);
    script.push(b'\n');
    vol.add_file("s/startup-sequence", &script)?;
    vol.add_file(name, exe)?;
    vol.set_bootable(true);
    vol.build()
}

/// A double-density Amiga floppy volume you fill with files and directories,
/// then [`build`](Volume::build) into a deterministic 880 KB `.adf` image.
///
/// ```
/// use format198x_commodore_amiga_adf::{FileSystem, Volume};
/// let mut vol = Volume::new("MyDisk", FileSystem::Ofs);
/// vol.add_file("c/hello", b"...").unwrap();
/// vol.add_file("s/startup-sequence", b"c/hello\n").unwrap();
/// vol.set_bootable(true);
/// let adf = vol.build().unwrap();
/// assert_eq!(adf.len(), 901_120);
/// ```
pub struct Volume {
    label: String,
    fs: FileSystem,
    geometry: Geometry,
    bootable: bool,
    tree: VolumeTree,
}

impl Volume {
    /// A new, empty volume with the given label and filesystem. Not bootable
    /// until [`set_bootable(true)`](Volume::set_bootable).
    pub fn new(label: &str, fs: FileSystem) -> Self {
        Volume {
            label: label.to_owned(),
            fs,
            geometry: DD,
            bootable: false,
            tree: VolumeTree::default(),
        }
    }

    /// Set whether the disk carries the boot bootstrap. A bootable disk runs
    /// `s/startup-sequence`; a data disk is mountable but does not boot.
    pub fn set_bootable(&mut self, bootable: bool) -> &mut Self {
        self.bootable = bootable;
        self
    }

    /// Choose the media this volume is written onto. Defaults to
    /// [`DD`](crate::DD), the 880 KB floppy every Amiga can read; pass
    /// [`HD`](crate::HD) for the 1.76 MB one an A3000/A4000 HD drive writes.
    ///
    /// [`DD_82`](crate::DD_82) adds two blank cylinders after a DD volume.
    ///
    /// Only the block count and the root block's position change — the volume
    /// structure, the boot block and both filesystems are identical either way.
    pub fn set_geometry(&mut self, geometry: Geometry) -> &mut Self {
        self.geometry = geometry;
        self
    }

    /// Add a file at `path` (slash-separated, e.g. `"s/startup-sequence"`),
    /// creating any intermediate directories. Protection defaults to a normal
    /// readable/executable file; use [`add_file_with_protection`] to override.
    ///
    /// [`add_file_with_protection`]: Volume::add_file_with_protection
    pub fn add_file(&mut self, path: &str, bytes: &[u8]) -> Result<&mut Self, Error> {
        self.add_file_with_protection(path, bytes, EXE_PROTECT)
    }

    /// Add a file with explicit AmigaDOS protection bits (active-low RWED; see
    /// the crate docs). Otherwise like [`add_file`](Volume::add_file).
    pub fn add_file_with_protection(
        &mut self,
        path: &str,
        bytes: &[u8],
        protect: u32,
    ) -> Result<&mut Self, Error> {
        self.tree.add_file_with_protection(path, bytes, protect)?;
        Ok(self)
    }

    /// Add an explicit (possibly empty) directory at `path`, creating any
    /// intermediate directories. Idempotent for an existing directory; errors
    /// if a file already occupies the path.
    pub fn add_dir(&mut self, path: &str) -> Result<&mut Self, Error> {
        self.tree.add_dir(path)?;
        Ok(self)
    }

    /// Build the deterministic `.adf` image — 901,120 bytes for the default
    /// [`DD`](crate::DD) geometry, 1,802,240 for [`HD`](crate::HD). Errors only
    /// if the tree does not fit on the disk or the volume label is invalid.
    ///
    /// Expressed over [`DiskMut`](crate::DiskMut): format a blank image, then
    /// place each entry. There is one implementation of putting a file on an
    /// Amiga disk, and both this builder and the mutator go through it, so
    /// neither can drift from the other.
    pub fn build(&self) -> Result<Vec<u8>, Error> {
        validate_name(&self.label, "volume name")?;
        let mut img = ImageMut::blank(self.geometry);
        {
            let mut disk = DiskMut::format(&mut img, &self.label, self.fs, self.bootable)?;
            self.tree.populate(disk.writer())?;
        }
        Ok(img)
    }
}
