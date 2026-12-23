use crate::{COPY_LEADER, Timing};

/// Fewest short pulses that count as a leader. The KERNAL writes 79 between
/// two copies.
const SHORTEST_LEADER: u64 = 20;

/// Pulses in a byte: the marker, eight bits and the parity bit.
const BYTE_PULSES: usize = 20;

/// Which of a block's two copies this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copy {
    /// The first. Its countdown bytes run from `$89` to `$81`.
    First,
    /// The second. Its countdown bytes run from `$09` to `$01`.
    Second,
}

impl Copy {
    const fn countdown(self) -> [u8; 9] {
        match self {
            Self::First => [0x89, 0x88, 0x87, 0x86, 0x85, 0x84, 0x83, 0x82, 0x81],
            Self::Second => [9, 8, 7, 6, 5, 4, 3, 2, 1],
        }
    }
}

/// One copy of a block, as found on a tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Which copy it is.
    pub copy: Copy,
    /// Its bytes, without the countdown and the checksum. A byte that could
    /// not be read is 0.
    pub data: Vec<u8>,
    /// Whether every byte's parity and the checksum are right.
    pub intact: bool,
}

impl Block {
    /// Find the blocks among a tape's pulses, in order.
    ///
    /// The tape's speed is measured from each leader. Anything that is not a
    /// block, such as a fast loader's data, is passed over.
    #[must_use]
    pub fn read_all(pulses: &[u32]) -> Vec<Self> {
        let mut blocks = Vec::new();
        let (mut sum, mut count) = (0u64, 0u64);
        let mut at = 0;
        while let Some(&pulse) = pulses.get(at) {
            let pulse = u64::from(pulse);
            // Within a sixth of the average so far, without dividing.
            if count > 0 && (pulse * count).abs_diff(sum) * 6 < sum {
                sum += pulse;
                count += 1;
            } else {
                if count >= SHORTEST_LEADER
                    && let Some((block, end)) = Self::read(pulses, at, sum / count)
                {
                    blocks.push(block);
                    at = end;
                    (sum, count) = (0, 0);
                    continue;
                }
                (sum, count) = (pulse, 1);
            }
            at += 1;
        }
        blocks
    }

    /// Read the block that starts at `at`, given the length of a short pulse.
    /// Returns it with the index after it.
    fn read(pulses: &[u32], mut at: usize, short: u64) -> Option<(Self, usize)> {
        let length = |i: usize| Length::of(u64::from(*pulses.get(i)?), short);
        let mut bytes = Vec::new();
        let mut intact = true;
        while length(at) == Some(Length::Long) && length(at + 1) == Some(Length::Medium) {
            let (mut byte, mut ones) = (0u8, 0);
            let mut good = true;
            for bit in 0..9 {
                let first = at + 2 + bit * 2;
                let one = match (length(first), length(first + 1)) {
                    (Some(Length::Short), Some(Length::Medium)) => false,
                    (Some(Length::Medium), Some(Length::Short)) => true,
                    _ => {
                        good = false;
                        false
                    }
                };
                ones += u8::from(one);
                if bit < 8 {
                    byte |= u8::from(one) << bit;
                }
            }
            good &= ones % 2 == 1;
            intact &= good;
            bytes.push(if good { byte } else { 0 });
            at += BYTE_PULSES;
        }
        let countdown = bytes.get(..9)?;
        let copy = [Copy::First, Copy::Second]
            .into_iter()
            .find(|c| c.countdown() == countdown)?;
        let (checksum, data) = bytes[9..].split_last()?;
        intact &= data.iter().fold(0, |sum, b| sum ^ b) == *checksum;
        let block = Self {
            copy,
            data: data.to_vec(),
            intact,
        };
        Some((block, at.min(pulses.len())))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Length {
    Short,
    Medium,
    Long,
}

impl Length {
    /// Sort a pulse by its ratio to a short one. The KERNAL's are 1.4 and 1.85
    /// times as long, and these limits are halfway between.
    fn of(pulse: u64, short: u64) -> Option<Self> {
        match pulse * 100 / short.max(1) {
            60..120 => Some(Self::Short),
            120..162 => Some(Self::Medium),
            162..240 => Some(Self::Long),
            _ => None,
        }
    }
}

/// Write both copies of a block, after a leader and before a gap.
pub(crate) fn write(pulses: &mut Vec<u32>, leader: usize, data: &[u8], timing: &Timing) {
    let checksum = data.iter().fold(0, |sum, b| sum ^ b);
    for (copy, leader) in [(Copy::First, leader), (Copy::Second, COPY_LEADER)] {
        pulses.extend(core::iter::repeat_n(timing.short, leader));
        let bytes = copy.countdown().into_iter().chain(data.iter().copied());
        for byte in bytes.chain([checksum]) {
            pulses.extend([timing.long, timing.medium]);
            let parity = byte.count_ones() % 2 == 0;
            for one in (0..8).map(|bit| byte >> bit & 1 == 1).chain([parity]) {
                pulses.extend(if one {
                    [timing.medium, timing.short]
                } else {
                    [timing.short, timing.medium]
                });
            }
        }
        if copy == Copy::First {
            // The end marker. The ROM's second copy has none.
            pulses.extend([timing.long, timing.short]);
        }
    }
    pulses.push(timing.gap);
}
