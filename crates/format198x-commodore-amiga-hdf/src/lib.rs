//! Write a deterministic 2 MiB Amiga hard disk image with one mountable
//! classic FFS data partition. The Rigid Disk Block describes a disk of
//! 128 cylinders, one head and 32 sectors per track. Cylinder zero holds
//! the partition table and the remaining cylinders hold the `DH1` volume.

use format198x_commodore_amiga_dos::layout::{BSIZE, put_u32, validate_name};
use format198x_commodore_amiga_dos::{FileSystem, VolumeTree, VolumeWriter};

pub use format198x_commodore_amiga_dos::Error;

const CYLINDERS: u32 = 128;
const SECTORS: u32 = 32;
const PARTITION_START: usize = SECTORS as usize * BSIZE;
const RECORD_WORDS: usize = 64;
const END_OF_LIST: u32 = u32::MAX;
const FFS: u32 = u32::from_be_bytes(*b"DOS\x01");

/// Length of the whole-drive image in bytes.
pub const IMAGE_SIZE: usize = CYLINDERS as usize * PARTITION_START;

/// A classic FFS data volume written into a fixed-size whole-drive HDF.
pub struct Volume {
    label: String,
    tree: VolumeTree,
}

impl Volume {
    /// Start an empty FFS volume. The label is checked when building the image.
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            tree: VolumeTree::default(),
        }
    }

    /// Add a file with a slash-separated relative path. Creates parent
    /// directories as needed. A path has up to 128 components, each 1 to 30
    /// ASCII bytes. Names are case-insensitive.
    pub fn add_file(&mut self, path: &str, bytes: &[u8]) -> Result<&mut Self, Error> {
        validate_path(path)?;
        self.tree.add_file(path, bytes)?;
        Ok(self)
    }

    /// Add a directory, including any missing parents. Adding an existing
    /// directory succeeds, and adding a directory over a file returns an error.
    pub fn add_dir(&mut self, path: &str) -> Result<&mut Self, Error> {
        validate_path(path)?;
        self.tree.add_dir(path)?;
        Ok(self)
    }

    /// Build the whole-drive image. Returns an error for an invalid volume
    /// label or if the tree exceeds the partition's capacity.
    ///
    /// ```
    /// use format198x_commodore_amiga_hdf::{IMAGE_SIZE, Volume};
    /// let mut disk = Volume::new("Example");
    /// disk.add_file("Docs/hello.txt", b"Hello, Amiga!\n").unwrap();
    /// let image = disk.build().unwrap();
    /// assert_eq!(image.len(), IMAGE_SIZE);
    /// assert_eq!(&image[..4], b"RDSK");
    /// ```
    pub fn build(&self) -> Result<Vec<u8>, Error> {
        validate_component(&self.label)?;
        let mut image = vec![0; IMAGE_SIZE];
        let (reserved, partition) = image.split_at_mut(PARTITION_START);
        let mut writer = VolumeWriter::format(partition, &self.label, FileSystem::Ffs)?;
        self.tree.populate(&mut writer)?;
        write_rdb(&mut reserved[..BSIZE]);
        write_partition(&mut reserved[BSIZE..2 * BSIZE]);
        Ok(image)
    }
}

fn validate_component(name: &str) -> Result<(), Error> {
    validate_name(name, "AmigaDOS name")?;
    if name
        .bytes()
        .any(|byte| byte.is_ascii_control() || matches!(byte, b':' | b'/'))
    {
        return Err(Error::BadPath {
            path: name.to_owned(),
            reason: "names cannot contain control characters, colons or slashes",
        });
    }
    Ok(())
}

fn validate_path(path: &str) -> Result<(), Error> {
    for (depth, component) in path.split('/').enumerate() {
        if matches!(component, "" | "." | "..") || depth >= 128 {
            return Err(Error::BadPath {
                path: path.to_owned(),
                reason: "expected 1 to 128 named components in a relative path",
            });
        }
        validate_component(component)?;
    }
    Ok(())
}

// Commodore Amiga NDK, devices/hardblocks.i (RigidDiskBlock, PartitionBlock)
// and dos/filehandler.h (DosEnvec).
fn write_rdb(block: &mut [u8]) {
    let fields = [
        (0, u32::from_be_bytes(*b"RDSK")),
        (3, 7), // Host ID
        (4, BSIZE as u32),
        (7, 1), // First PART block
        (16, CYLINDERS),
        (17, SECTORS),
        (18, 1),             // Heads
        (19, 1),             // Interleave
        (20, CYLINDERS),     // Park
        (24, CYLINDERS),     // Write precompensation
        (25, CYLINDERS),     // Reduced write current
        (26, 3),             // Step rate
        (32, 0),             // First RDB block
        (33, SECTORS - 1),   // Last RDB block
        (34, 1),             // First usable cylinder
        (35, CYLINDERS - 1), // Last usable cylinder
        (36, SECTORS),       // Cylinder blocks
        (38, 1),             // Highest used RDB block
    ];
    for (word, value) in fields {
        put_u32(block, word * 4, value);
    }
    for word in [6, 8, 9, 10, 11, 12, 13, 14, 15] {
        put_u32(block, word * 4, END_OF_LIST);
    }
    seal(block);
}

fn write_partition(block: &mut [u8]) {
    put_u32(block, 0, u32::from_be_bytes(*b"PART"));
    put_u32(block, 3 * 4, 7);
    put_u32(block, 4 * 4, END_OF_LIST);
    // Zero partition flags mean automount the partition as a data volume.
    block[36..40].copy_from_slice(b"\x03DH1");
    let environment = [
        16, // Highest environment index present
        (BSIZE / 4) as u32,
        0, // Sector origin
        1, // Surfaces
        1, // Sectors per filesystem block
        SECTORS,
        2, // Reserved boot blocks
        0, // Preallocation
        0, // Interleave
        1, // First cylinder
        CYLINDERS - 1,
        30,          // Number of buffers
        0,           // Buffer memory type
        0x0001_fe00, // Maximum transfer in bytes
        0x7fff_fffe, // DMA address mask
        0,           // Boot priority
        FFS,
    ];
    for (index, value) in environment.into_iter().enumerate() {
        put_u32(block, (32 + index) * 4, value);
    }
    seal(block);
}

fn seal(block: &mut [u8]) {
    put_u32(block, 4, RECORD_WORDS as u32);
    let (words, _) = block.as_chunks::<4>();
    let sum = words[..RECORD_WORDS].iter().fold(0u32, |sum, word| {
        sum.wrapping_add(u32::from_be_bytes(*word))
    });
    put_u32(block, 8, sum.wrapping_neg());
}
