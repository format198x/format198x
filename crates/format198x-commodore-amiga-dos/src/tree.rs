use crate::layout::{EXE_PROTECT, name_eq, validate_name};
use crate::{Error, VolumeWriter};

/// A directory in the volume tree: named children in insertion order.
#[derive(Default)]
struct DirNode {
    entries: Vec<(String, Child)>,
}

enum Child {
    File { bytes: Vec<u8>, protect: u32 },
    Dir(DirNode),
}

impl DirNode {
    /// Get-or-create a child directory named `name`; error if a *file* already
    /// occupies that name.
    fn dir_child(&mut self, name: &str, path: &str) -> Result<&mut DirNode, Error> {
        if let Some(i) = self
            .entries
            .iter()
            .position(|(n, _)| name_eq(n, name, false))
        {
            match &mut self.entries[i].1 {
                Child::Dir(d) => Ok(d),
                Child::File { .. } => Err(Error::BadPath {
                    path: path.to_owned(),
                    reason: "a path component is a file, not a directory",
                }),
            }
        } else {
            self.entries
                .push((name.to_owned(), Child::Dir(DirNode::default())));
            let last = self.entries.len() - 1;
            match &mut self.entries[last].1 {
                Child::Dir(d) => Ok(d),
                _ => unreachable!(),
            }
        }
    }

    fn has(&self, name: &str) -> bool {
        self.entries.iter().any(|(n, _)| name_eq(n, name, false))
    }
}

/// Split a slash-separated path into validated, non-empty components.
pub fn split_path(path: &str) -> Result<Vec<String>, Error> {
    let parts: Vec<String> = path
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if parts.is_empty() {
        return Err(Error::BadPath {
            path: path.to_owned(),
            reason: "empty path",
        });
    }
    for p in &parts {
        validate_name(p, "path component")?;
    }
    Ok(parts)
}

/// Files and directories in their deterministic allocation order.
#[derive(Default)]
pub struct VolumeTree(DirNode);

impl VolumeTree {
    /// Add a file at `path` (slash-separated, e.g. `"s/startup-sequence"`),
    /// creating any intermediate directories. Protection defaults to a normal
    /// readable/executable file; use [`add_file_with_protection`] to override.
    ///
    /// [`add_file_with_protection`]: VolumeTree::add_file_with_protection
    pub fn add_file(&mut self, path: &str, bytes: &[u8]) -> Result<&mut Self, Error> {
        self.add_file_with_protection(path, bytes, EXE_PROTECT)
    }

    /// Add a file with explicit AmigaDOS protection bits (active-low RWED).
    /// Otherwise like [`add_file`](Self::add_file).
    pub fn add_file_with_protection(
        &mut self,
        path: &str,
        bytes: &[u8],
        protect: u32,
    ) -> Result<&mut Self, Error> {
        let parts = split_path(path)?;
        let (dirs, leaf) = parts.split_at(parts.len() - 1);
        let leaf = &leaf[0];
        let mut cur = &mut self.0;
        for d in dirs {
            cur = cur.dir_child(d, path)?;
        }
        if cur.has(leaf) {
            return Err(Error::BadPath {
                path: path.to_owned(),
                reason: "already exists",
            });
        }
        cur.entries.push((
            leaf.clone(),
            Child::File {
                bytes: bytes.to_vec(),
                protect,
            },
        ));
        Ok(self)
    }

    /// Add an explicit (possibly empty) directory at `path`, creating any
    /// intermediate directories. Idempotent for an existing directory; errors
    /// if a file already occupies the path.
    pub fn add_dir(&mut self, path: &str) -> Result<&mut Self, Error> {
        let parts = split_path(path)?;
        let mut cur = &mut self.0;
        for p in &parts {
            cur = cur.dir_child(p, path)?;
        }
        Ok(self)
    }

    /// Allocate the tree inside a newly formatted, empty volume.
    ///
    /// If the tree exceeds the volume capacity, the caller discards the
    /// partially populated image.
    pub fn populate(&self, writer: &mut VolumeWriter<'_>) -> Result<(), Error> {
        place_tree(writer, &self.0, writer.root())?;
        writer.reseal();
        Ok(())
    }
}
/// Place `dir`'s children under `parent`, depth first in insertion order.
///
/// The order is the contract: block numbers fall out of the order they are
/// asked for, so walking the tree this way is what keeps a given input
/// producing a given image, byte for byte.
fn place_tree(disk: &mut VolumeWriter<'_>, dir: &DirNode, parent: u32) -> Result<(), Error> {
    for (name, child) in &dir.entries {
        match child {
            Child::File { bytes, protect } => {
                disk.place_file(parent, name, bytes, *protect)?;
            }
            Child::Dir(sub) => {
                let hdr = disk.place_dir(parent, name)?;
                place_tree(disk, sub, hdr)?;
            }
        }
    }
    Ok(())
}
