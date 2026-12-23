//! Helpers that build writer arguments from fuzzer input.
//!
//! The writer targets draw their arguments from an `Unstructured`. Payloads are sized
//! independently of how many input bytes remain: a short seed is cycled up to the length
//! asked for, so a small input can still fill a disk.
#![allow(dead_code)]

use libfuzzer_sys::arbitrary::Unstructured;

/// A length in `0..=max`, drawn from the input.
pub fn len(u: &mut Unstructured<'_>, max: usize) -> usize {
    u.int_in_range(0..=max).unwrap_or(0)
}

/// A boolean drawn from the input.
pub fn flag(u: &mut Unstructured<'_>) -> bool {
    u.arbitrary().unwrap_or(false)
}

/// A value drawn from the input.
pub fn num<T: for<'a> libfuzzer_sys::arbitrary::Arbitrary<'a> + Default>(
    u: &mut Unstructured<'_>,
) -> T {
    u.arbitrary().unwrap_or_default()
}

/// Up to `max` bytes: a seed taken from the input and cycled to the chosen length.
pub fn payload(u: &mut Unstructured<'_>, max: usize) -> Vec<u8> {
    let want = len(u, max);
    if want == 0 {
        return Vec::new();
    }
    // One time in four, a single repeated byte: long runs for the run-length coders.
    let seed_len = if len(u, 3) == 0 {
        1
    } else {
        len(u, 64.min(want))
    }
    .min(u.len());
    let seed = u.bytes(seed_len).unwrap_or(&[]).to_vec();
    if seed.is_empty() {
        return vec![0; want];
    }
    seed.iter().copied().cycle().take(want).collect()
}

/// A name of up to `max` characters, mostly from `alphabet`, with an occasional arbitrary
/// character (ASCII control, high-bit or multi-byte) to test rejection paths.
pub fn name_from(u: &mut Unstructured<'_>, max: usize, alphabet: &[u8]) -> String {
    let n = len(u, max);
    let mut s = String::new();
    for _ in 0..n {
        let pick: u8 = num(u);
        if pick < 245 && !alphabet.is_empty() {
            s.push(char::from(alphabet[usize::from(pick) % alphabet.len()]));
        } else {
            s.push(u.arbitrary::<char>().unwrap_or('?'));
        }
    }
    s
}

pub const ALNUM_SPACE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 ";
pub const PRINTABLE: &[u8] =
    b" !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";

/// Printable ASCII name, plus the occasional hostile character.
pub fn name(u: &mut Unstructured<'_>, max: usize) -> String {
    name_from(u, max, PRINTABLE)
}

/// A name of up to `max` characters, one for each byte of any value, with an occasional
/// arbitrary character to test rejection paths.
pub fn petscii_name(u: &mut Unstructured<'_>, max: usize) -> String {
    let n = len(u, max);
    (0..n)
        .map(|_| {
            if len(u, 63) == 0 {
                u.arbitrary::<char>().unwrap_or('?')
            } else {
                char::from(num::<u8>(u))
            }
        })
        .collect()
}

/// Splits a writer target's input into its mode and the rest. A mode of zero (one input in
/// eight) means "treat the rest as a file to parse and re-serialise"; any other mode builds
/// arguments for the writers from the rest. The split lets reader seeds, prefixed with a zero
/// byte, drive the re-parse path.
pub fn split(data: &[u8]) -> Option<(bool, &[u8])> {
    let (&mode, rest) = data.split_first()?;
    Some((mode & 7 == 0, rest))
}

/// Exactly `n` bytes, from a seed in the input cycled to length.
pub fn exact(u: &mut Unstructured<'_>, n: usize) -> Vec<u8> {
    let mut v = payload(u, n);
    v.resize(n, 0);
    // `payload` picks its own length; re-cycle so the whole buffer carries the seed.
    if v.iter().all(|&b| b == 0) && n > 0 {
        let seed = u.bytes(u.len().min(16)).unwrap_or(&[]).to_vec();
        if !seed.is_empty() {
            v = seed.iter().copied().cycle().take(n).collect();
        }
    }
    v
}

/// A fixed-size array filled from the input.
pub fn array<const N: usize>(u: &mut Unstructured<'_>) -> [u8; N] {
    let mut out = [0u8; N];
    let fill = payload(u, N);
    out[..fill.len()].copy_from_slice(&fill);
    out
}

/// Exactly `n` bytes made of runs of a few byte values (including `$ED` and `$00`), which is
/// what run-length coders find hard.
pub fn runs(u: &mut Unstructured<'_>, n: usize) -> Vec<u8> {
    const VALUES: [u8; 5] = [0xED, 0x00, 0x01, 0xFF, 0x7E];
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let value = if len(u, 4) == 0 {
            num(u)
        } else {
            VALUES[len(u, 4)]
        };
        let run = match len(u, 5) {
            0 => 1,
            1 => 2 + len(u, 3),
            2 => 4 + len(u, 3),
            3 => 250 + len(u, 8),
            _ => 1 + len(u, 40),
        };
        for _ in 0..run.min(n - out.len()) {
            out.push(value);
        }
    }
    out
}
