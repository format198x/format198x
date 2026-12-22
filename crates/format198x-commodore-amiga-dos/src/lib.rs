//! Shared writer for classic AmigaDOS OFS and FFS volumes.
//!
//! The caller supplies the bounded volume bytes. Disk containers and boot
//! code are owned by the ADF and HDF crates.

mod error;
mod fs;
#[doc(hidden)]
pub mod layout;
mod tree;
mod write;

pub use error::Error;
pub use fs::FileSystem;
pub use tree::VolumeTree;
#[doc(hidden)]
pub use tree::split_path;
pub use write::VolumeWriter;
