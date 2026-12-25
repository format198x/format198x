//! `.cas` images: the records' bytes, with a mark in place of each leader.

use crate::{Error, Leader, Record, file};

/// Stands for a leader. It is always at a multiple of eight bytes.
pub const CAS_SYNC: [u8; 8] = [0x1f, 0xa6, 0xde, 0xba, 0xcc, 0x13, 0x7d, 0x74];

/// The records in a `.cas` image.
///
/// The image doesn't say how long a leader is, so a record that names a file
/// is given a long one and any other a short one. Nor does it give a record's
/// length: up to seven zeros may follow the real bytes.
///
/// # Errors
///
/// Returns [`Error::NotACas`] if there is no sync mark. Bytes before the first
/// mark are ignored.
pub fn read_cas(bytes: &[u8]) -> Result<Vec<Record>, Error> {
    let mut records: Vec<Record> = Vec::new();
    for chunk in bytes.chunks(CAS_SYNC.len()) {
        if chunk == CAS_SYNC {
            records.push(Record {
                leader: Leader::Short,
                data: Vec::new(),
            });
        } else if let Some(record) = records.last_mut() {
            record.data.extend_from_slice(chunk);
        }
    }
    if records.is_empty() {
        return Err(Error::NotACas);
    }
    for record in &mut records {
        if file::is_header(&record.data) {
            record.leader = Leader::Long;
        }
    }
    Ok(records)
}

/// A `.cas` image of these records, with zeros after each one that isn't a
/// multiple of eight bytes long.
///
/// # Errors
///
/// Returns [`Error::SyncInData`] if a record holds the sync mark where it would
/// be read as the start of another. That tape can be recorded, but not stored
/// as a `.cas` image.
pub fn write_cas(records: &[Record]) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    for record in records {
        if record.data.chunks(CAS_SYNC.len()).any(|c| c == CAS_SYNC) {
            return Err(Error::SyncInData);
        }
        bytes.resize(bytes.len().next_multiple_of(CAS_SYNC.len()), 0);
        bytes.extend(CAS_SYNC);
        bytes.extend(&record.data);
    }
    Ok(bytes)
}
