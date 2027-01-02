use std::fmt;

/// Why an archive couldn't be unpacked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The file doesn't start with `DMS!`.
    NotDms,
    /// The file is an FMS archive, which holds files instead of a disk.
    NotADisk,
    /// The file stops before the end of a track.
    Truncated,
    /// The archive's own header doesn't match its checksum.
    DamagedHeader,
    /// A track's header doesn't match its checksum, so what follows can't be found.
    DamagedTrackHeader,
    /// This track doesn't match a checksum, or doesn't unpack.
    DamagedTrack(u16),
    /// This track is packed in a way DMS never used.
    UnknownMode {
        /// The track's number.
        track: u16,
        /// The mode it names. DMS used 0 to 6.
        mode: u8,
    },
    /// This track is a different size from the ones before it, or no whole number of sectors.
    WrongTrackSize(u16),
    /// The header says this track is in the archive, and it isn't.
    MissingTrack(u16),
    /// The archive holds no tracks of a disk.
    NoTracks,
    /// The archive holds far more tracks than a disk has.
    TooManyTracks,
    /// The archive needs a password: see
    /// [`Archive::read_with_password`](crate::Archive::read_with_password).
    Encrypted,
    /// The password is wrong, or the archive was damaged before it was encrypted.
    WrongPassword,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDms => write!(f, "this isn't a DMS archive"),
            Self::NotADisk => write!(f, "this archive holds files, not a disk"),
            Self::Truncated => write!(f, "the archive stops partway through a track"),
            Self::DamagedHeader => write!(f, "the archive's header is damaged"),
            Self::DamagedTrackHeader => write!(f, "the header of a track is damaged"),
            Self::DamagedTrack(track) => write!(f, "track {track} is damaged"),
            Self::UnknownMode { track, mode } => {
                write!(f, "track {track} is packed in an unknown way ({mode})")
            }
            Self::WrongTrackSize(track) => write!(f, "track {track} is the wrong size"),
            Self::MissingTrack(track) => write!(f, "track {track} is missing from the archive"),
            Self::NoTracks => write!(f, "the archive has no disk tracks in it"),
            Self::TooManyTracks => write!(f, "the archive has too many tracks for one disk"),
            Self::Encrypted => write!(f, "the archive needs a password"),
            Self::WrongPassword => write!(f, "the password is wrong"),
        }
    }
}

impl std::error::Error for Error {}
