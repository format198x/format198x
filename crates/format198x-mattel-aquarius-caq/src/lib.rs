//! Mattel Aquarius `.caq` cassette images.
//!
//! The layout is the one the machine's own ROM writes and reads (Mattel and
//! Microsoft, 1982, revision S2). `CSAVE` is at `$1C08`, `CLOAD` at `$1C2C`,
//! and the array versions of both are at `$0C62`.
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use core::fmt;

/// `$FF` bytes in a leader, as the ROM writes them (`$1BBC`). A zero follows.
pub const LEADER_LENGTH: usize = 12;

/// `$FF` bytes the ROM must see in a row before it takes them for a leader
/// (`$1BCE`).
pub const SHORTEST_LEADER: usize = 6;

/// Bytes in a name. A shorter one is filled out with zeros.
pub const NAME_LENGTH: usize = 6;

/// Zeros the ROM writes after a program or an array (`$1C1C`).
pub const TAIL_LENGTH: usize = 15;

/// What an array has in place of a name (`$0C7C`).
const ARRAY_MARK: [u8; NAME_LENGTH] = *b"######";

/// Zeros in a row that end a program when the ROM reads it (`$1D5C`).
const PROGRAM_END: usize = 10;

/// One thing saved on a tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recording {
    /// A BASIC program, from `CSAVE "NAME"`.
    Program {
        /// Its name, without the zeros that fill it out.
        name: Vec<u8>,
        /// Its lines as they sit in memory, with the two zeros that end them.
        data: Vec<u8>,
    },
    /// A numeric array, from `CSAVE* A`. Its name isn't saved.
    Array(Vec<u8>),
}

/// Why an image could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes hold no leader, so they are not a tape image.
    NoLeader,
    /// The image ends inside a recording's name.
    ShortName,
    /// The image ends before this program does.
    UnfinishedProgram(Vec<u8>),
    /// A name to be written is over six bytes, or ends in a zero.
    BadName(Vec<u8>),
    /// A program to be written doesn't end with the three zeros that close its
    /// last line and its list of lines, or has ten zeros in a row before that.
    BadProgram,
    /// This recording, counted from 0, holds bytes that would be read back as
    /// something else.
    Ambiguous(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLeader => write!(f, "no Aquarius tape leader found"),
            Self::ShortName => write!(f, "the tape ends inside a recording's name"),
            Self::UnfinishedProgram(name) => write!(
                f,
                "the tape ends before the program \"{}\" does",
                name.escape_ascii()
            ),
            Self::BadName(name) => write!(
                f,
                "\"{}\" can't be a name; it can be {NAME_LENGTH} bytes, and can't end in a zero",
                name.escape_ascii()
            ),
            Self::BadProgram => write!(f, "the bytes are not a stored BASIC program"),
            Self::Ambiguous(index) => write!(
                f,
                "recording {index} holds bytes that look like another recording"
            ),
        }
    }
}

impl core::error::Error for Error {}

/// Reads every recording in a `.caq` image.
///
/// Like the ROM, it skips anything between recordings that isn't a leader.
///
/// # Errors
///
/// Returns an error if there is no leader, or the image ends inside a name or a
/// program.
pub fn read_caq(image: &[u8]) -> Result<Vec<Recording>, Error> {
    let mut recordings = Vec::new();
    let mut next = after_leader(image, 0).ok_or(Error::NoLeader)?;
    loop {
        let body = next + NAME_LENGTH;
        let name = image.get(next..body).ok_or(Error::ShortName)?;
        let (recording, end) = if name == ARRAY_MARK && !leader_at(image, body) {
            read_array(image, body)
        } else {
            read_program(image, name, body)?
        };
        recordings.push(recording);
        match after_leader(image, end) {
            Some(start) => next = start,
            None => return Ok(recordings),
        }
    }
}

/// Writes recordings as the ROM would save them, one after another.
///
/// # Errors
///
/// Returns an error for a name or a program a tape can't hold, or for bytes
/// that would be read back differently.
pub fn write_caq(recordings: &[Recording]) -> Result<Vec<u8>, Error> {
    let mut image = Vec::new();
    for recording in recordings {
        push_leader(&mut image);
        match recording {
            Recording::Program { name, data } => {
                if name.len() > NAME_LENGTH || name.last() == Some(&0) {
                    return Err(Error::BadName(name.clone()));
                }
                let start = image.len();
                image.extend_from_slice(name);
                image.resize(start + NAME_LENGTH, 0);
                push_leader(&mut image);
                image.extend_from_slice(data);
            }
            Recording::Array(data) => {
                image.extend_from_slice(&ARRAY_MARK);
                image.extend_from_slice(data);
            }
        }
        let end = image.len() + TAIL_LENGTH;
        image.resize(end, 0);
        if let Recording::Program { data, .. } = recording
            && program_length(&image[end - TAIL_LENGTH - data.len()..]) != Some(data.len())
        {
            return Err(Error::BadProgram);
        }
    }
    if recordings.is_empty() {
        return Ok(image);
    }
    let read = read_caq(&image)?;
    let differs = |index: &usize| read.get(*index) != recordings.get(*index);
    match (0..recordings.len()).find(differs) {
        Some(index) => Err(Error::Ambiguous(index)),
        None if read.len() > recordings.len() => Err(Error::Ambiguous(recordings.len() - 1)),
        None => Ok(image),
    }
}

fn push_leader(image: &mut Vec<u8>) {
    image.extend([0xff; LEADER_LENGTH]);
    image.push(0);
}

/// Where the next leader ends, looking from `from` as the ROM does.
fn after_leader(image: &[u8], from: usize) -> Option<usize> {
    let mut count = 0;
    for (index, &byte) in image.iter().enumerate().skip(from) {
        match byte {
            0xff => count += 1,
            0 if count >= SHORTEST_LEADER => return Some(index + 1),
            _ => count = 0,
        }
    }
    None
}

/// Whether a leader of the ROM's own length starts here.
fn leader_at(image: &[u8], at: usize) -> bool {
    let leader = image
        .get(at..)
        .and_then(|rest| rest.split_at_checked(LEADER_LENGTH));
    leader.is_some_and(|(ones, rest)| ones == [0xff; LEADER_LENGTH] && rest.first() == Some(&0))
}

/// Reads an array, and where to look for the next recording. Its bytes could
/// hold anything, so only what the ROM writes around a new recording ends it.
fn read_array(image: &[u8], start: usize) -> (Recording, usize) {
    let mut zeros = 0;
    let mut end = image.len();
    for (index, &byte) in image.iter().enumerate().skip(start) {
        if byte == 0xff && zeros >= TAIL_LENGTH && recording_at(image, index) {
            end = index;
            break;
        }
        zeros = if byte == 0 { zeros + 1 } else { 0 };
    }
    let data = &image[start..end];
    let tail = data.iter().rev().take(TAIL_LENGTH);
    let tail = tail.take_while(|&&byte| byte == 0).count();
    (Recording::Array(data[..data.len() - tail].to_vec()), end)
}

/// Whether a whole leader starts here, with an array's mark or a program's name
/// and second leader after it.
fn recording_at(image: &[u8], at: usize) -> bool {
    let name = at + LEADER_LENGTH + 1;
    let body = name + NAME_LENGTH;
    leader_at(image, at) && (image.get(name..body) == Some(&ARRAY_MARK) || leader_at(image, body))
}

fn read_program(image: &[u8], name: &[u8], body: usize) -> Result<(Recording, usize), Error> {
    let used = name.iter().rposition(|&byte| byte != 0);
    let name = name[..used.map_or(0, |last| last + 1)].to_vec();
    let found = after_leader(image, body)
        .and_then(|start| Some((start, start + program_length(&image[start..])?)));
    let Some((start, end)) = found else {
        return Err(Error::UnfinishedProgram(name));
    };
    let data = image[start..end].to_vec();
    Ok((Recording::Program { name, data }, end))
}

/// The length of a program at the start of `bytes`. The ROM stops at the tenth
/// zero in a row. The first closes the last line, and the next two end the list
/// of lines. A program with no lines has only those two.
fn program_length(bytes: &[u8]) -> Option<usize> {
    let zeros = bytes
        .windows(PROGRAM_END)
        .position(|window| window.iter().all(|&byte| byte == 0))?;
    Some(if zeros == 0 { 2 } else { zeros + 3 })
}
