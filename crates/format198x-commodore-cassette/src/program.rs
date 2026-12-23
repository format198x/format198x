use crate::block::{Block, Copy, write};
use crate::{Error, HEADER_LEADER, PROGRAM_LEADER, Timing};

/// Bytes in a header.
pub const HEADER_LENGTH: usize = 192;

/// The most bytes a name can hold. The KERNAL shows the first 16.
pub const NAME_LENGTH: usize = HEADER_LENGTH - 5;

/// Where a program loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramKind {
    /// Header type 1, which `SAVE"NAME"` writes. `LOAD"NAME"` puts it where
    /// BASIC programs start, and `LOAD"NAME",1,1` at its own address.
    Relocatable,
    /// Header type 3, which `SAVE"NAME",1,1` writes. It always loads at its
    /// own address.
    Fixed,
}

/// A program on a tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Where it loads.
    pub kind: ProgramKind,
    /// Its name, in PETSCII, without the spaces that pad it.
    pub name: Vec<u8>,
    /// The address its first byte came from.
    pub load_address: u16,
    /// Its bytes.
    pub data: Vec<u8>,
}

impl Program {
    /// The program as pulses: its header, then itself, each after a leader and
    /// before a gap.
    ///
    /// # Errors
    ///
    /// Refuses an empty program, one that runs past 64 KB, and a name that
    /// would not read back the same.
    pub fn to_pulses(&self, timing: &Timing) -> Result<Vec<u32>, Error> {
        let mut pulses = Vec::new();
        write(&mut pulses, HEADER_LEADER, &self.header()?, timing);
        write(&mut pulses, PROGRAM_LEADER, &self.data, timing);
        Ok(pulses)
    }

    /// The header's 192 bytes.
    fn header(&self) -> Result<[u8; HEADER_LENGTH], Error> {
        if self.data.is_empty() {
            return Err(Error::Empty);
        }
        if self.name.len() > NAME_LENGTH || self.name.last() == Some(&b' ') {
            return Err(Error::BadName(self.name.clone()));
        }
        // The header holds the address after the last byte, so $FFFF is out of
        // reach.
        let end = usize::from(self.load_address) + self.data.len();
        let end = u16::try_from(end).map_err(|_| Error::TooLong(self.data.len()))?;
        let mut header = [b' '; HEADER_LENGTH];
        header[0] = match self.kind {
            ProgramKind::Relocatable => 1,
            ProgramKind::Fixed => 3,
        };
        header[1..3].copy_from_slice(&self.load_address.to_le_bytes());
        header[3..5].copy_from_slice(&end.to_le_bytes());
        header[5..5 + self.name.len()].copy_from_slice(&self.name);
        Ok(header)
    }

    /// Read every program among a tape's pulses, in order.
    ///
    /// Each is a result of its own, so that one damaged or odd program does not
    /// hide the rest. Sequential files and end-of-tape headers are passed over,
    /// and so is anything that is not a block.
    ///
    /// A block counts as damaged only if neither copy is intact. The KERNAL
    /// goes further, and can mend one copy from the other. Some commercial
    /// loaders give a length that is not the program's, to hide it, and
    /// [`Block::read_all`] still reads those.
    #[must_use]
    pub fn read_all(pulses: &[u32]) -> Vec<Result<Self, Error>> {
        let mut blocks = Vec::new();
        let mut found = Block::read_all(pulses).into_iter().peekable();
        while let Some(first) = found.next() {
            let second = (first.copy == Copy::First)
                .then(|| found.next_if(|b| b.copy == Copy::Second))
                .flatten();
            let copies = [Some(first), second].into_iter().flatten();
            blocks.push(copies.into_iter().find(|b| b.intact).map(|b| b.data));
        }
        let mut programs = Vec::new();
        let mut blocks = blocks.into_iter().enumerate();
        while let Some((block, header)) = blocks.next() {
            let Some(header) = header else {
                programs.push(Err(Error::Damaged { block }));
                continue;
            };
            if let Some(mut program) = Self::from_header(&header) {
                programs.push(match blocks.next() {
                    None => Err(Error::MissingProgram { name: program.name }),
                    Some((block, None)) => Err(Error::Damaged { block }),
                    Some((_, Some(data))) => {
                        let expected = u16::from_le_bytes([header[3], header[4]]);
                        let expected = usize::from(expected.wrapping_sub(program.load_address));
                        let found = data.len();
                        program.data = data;
                        if found == expected {
                            Ok(program)
                        } else {
                            Err(Error::WrongLength { expected, found })
                        }
                    }
                });
            }
        }
        programs
    }

    /// A program with no bytes yet, if this block is a program's header.
    fn from_header(header: &[u8]) -> Option<Self> {
        if header.len() != HEADER_LENGTH {
            return None;
        }
        let kind = match header[0] {
            1 => ProgramKind::Relocatable,
            3 => ProgramKind::Fixed,
            _ => return None,
        };
        let name = &header[5..];
        let end = name.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
        Some(Self {
            kind,
            name: name[..end].to_vec(),
            load_address: u16::from_le_bytes([header[1], header[2]]),
            data: Vec::new(),
        })
    }
}
