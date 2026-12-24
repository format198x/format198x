//! A small LHA writer, so tests and fuzz seeds need no real archives.
//!
//! It packs plainly rather than tightly. Lhasa reads what it writes: see
//! `tests/lhasa.rs`.

// Each test file uses some of this.
#![allow(dead_code)]

/// CRC-16, a bit at a time.
pub fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0, |crc, &byte| {
        (0..8).fold(crc ^ u16::from(byte), |crc, _| {
            (crc >> 1) ^ if crc & 1 == 1 { 0xA001 } else { 0 }
        })
    })
}

#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    used: u32,
}

impl Bits {
    /// Write the low `n` bits of `value`, high bit first.
    fn put(&mut self, value: usize, n: u32) {
        for bit in (0..n).rev() {
            if self.used.is_multiple_of(8) {
                self.out.push(0);
            }
            let last = self.out.last_mut().expect("a byte");
            *last |= ((value >> bit & 1) as u8) << (7 - self.used % 8);
            self.used += 1;
        }
    }
}

#[derive(Clone, Copy)]
enum Token {
    Literal(u8),
    /// A length, and how far back less one.
    Match(usize, usize),
}

/// Find matches greedily, starting with a window full of spaces.
fn tokens(data: &[u8], window: usize, longest: usize) -> Vec<Token> {
    let mut all = vec![b' '; window];
    all.extend_from_slice(data);
    let mut latest = std::collections::HashMap::new();
    for at in window.saturating_sub(300)..window - 3 {
        latest.insert([b' '; 3], at);
    }
    let mut out = Vec::new();
    let mut at = window;
    while at < all.len() {
        let found = all
            .get(at..at + 3)
            .and_then(|key| latest.get(key))
            .copied()
            .filter(|&from| at - from <= window)
            .map(|from| {
                let length = (0..longest.min(all.len() - at))
                    .take_while(|&i| all[from + i] == all[at + i])
                    .count();
                (length, at - from - 1)
            });
        let step = match found {
            Some((length, back)) => {
                out.push(Token::Match(length, back));
                length
            }
            None => {
                out.push(Token::Literal(all[at]));
                1
            }
        };
        for i in at..at + step {
            if let Some(key) = all.get(i..i + 3) {
                latest.insert([key[0], key[1], key[2]], i);
            }
        }
        at += step;
    }
    out
}

/// Huffman code lengths. Up to 4,000 uses can't need more than 16 bits.
fn lengths(uses: &[usize]) -> Vec<u8> {
    let mut out = vec![0; uses.len()];
    let mut groups: Vec<(usize, Vec<usize>)> = uses
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(symbol, n)| (*n, vec![symbol]))
        .collect();
    while groups.len() > 1 {
        groups.sort_by_key(|group| std::cmp::Reverse(group.0));
        let a = groups.pop().expect("two groups");
        let b = groups.pop().expect("two groups");
        let mut symbols = a.1;
        symbols.extend(b.1);
        for &symbol in &symbols {
            out[symbol] += 1;
        }
        groups.push((a.0 + b.0, symbols));
    }
    out
}

/// Canonical codes for code lengths.
fn codes(lengths: &[u8]) -> Vec<usize> {
    let mut out = vec![0; lengths.len()];
    let mut next = 0;
    for length in 1..=16 {
        next <<= 1;
        for (symbol, _) in lengths.iter().enumerate().filter(|(_, l)| **l == length) {
            out[symbol] = next;
            next += 1;
        }
    }
    out
}

struct Code {
    lengths: Vec<u8>,
    codes: Vec<usize>,
}

impl Code {
    fn new(uses: &[usize]) -> Self {
        let lengths = lengths(uses);
        let codes = codes(&lengths);
        Self { lengths, codes }
    }

    fn put(&self, bits: &mut Bits, symbol: usize) {
        bits.put(self.codes[symbol], self.lengths[symbol].into());
    }

    /// How many lengths must be written, or none for a code of one symbol.
    fn count(&self) -> Option<usize> {
        self.lengths.iter().rposition(|&l| l != 0).map(|n| n + 1)
    }
}

fn put_short_code(bits: &mut Bits, code: &Code, uses: &[usize], count_bits: u32, gap: bool) {
    let Some(count) = code.count() else {
        bits.put(0, count_bits);
        let only = uses.iter().position(|&n| n > 0).unwrap_or(0);
        return bits.put(only, count_bits);
    };
    bits.put(count, count_bits);
    let mut i = 0;
    while i < count {
        let length = usize::from(code.lengths[i]);
        if length < 7 {
            bits.put(length, 3);
        } else {
            bits.put((1 << (length - 3)) - 2, length as u32 - 3);
        }
        i += 1;
        if gap && i == 3 {
            let zeros = code.lengths[3..count.min(6)]
                .iter()
                .take_while(|l| **l == 0)
                .count();
            bits.put(zeros, 2);
            i += zeros;
        }
    }
}

/// Pack as `-lh4-` to `-lh7-`. The window is a power of two.
pub fn pack_lh5(data: &[u8], window: usize) -> Vec<u8> {
    let (distance_symbols, count_bits) = match window.trailing_zeros() {
        12 | 13 => (14, 4),
        15 => (16, 5),
        16 => (17, 5),
        other => panic!("no method has a {other}-bit window"),
    };
    let distance_symbol = |back: usize| (usize::BITS - back.leading_zeros()) as usize;
    let mut bits = Bits::default();
    for block in tokens(data, window, 256).chunks(4000) {
        let mut main_uses = vec![0; 510];
        let mut distance_uses = vec![0; distance_symbols];
        for token in block {
            match *token {
                Token::Literal(byte) => main_uses[usize::from(byte)] += 1,
                Token::Match(length, back) => {
                    main_uses[253 + length] += 1;
                    distance_uses[distance_symbol(back)] += 1;
                }
            }
        }
        let main = Code::new(&main_uses);
        let distances = Code::new(&distance_uses);

        // Spell the main code's lengths: a symbol, an extra value, its bits.
        let mut spelled = Vec::new();
        let count = main.count();
        let mut i = 0;
        while i < count.unwrap_or(0) {
            let length = usize::from(main.lengths[i]);
            let run = main.lengths[i..].iter().take_while(|l| **l == 0).count();
            let (item, step) = match run {
                0 => ((length + 2, 0, 0), 1),
                1 | 2 => ((0, 0, 0), 1),
                3..=18 => ((1, run - 3, 4), run),
                19 => ((1, 15, 4), 18),
                _ => ((2, run - 20, 9), run),
            };
            spelled.push(item);
            i += step;
        }
        let mut packing_uses = vec![0; 19];
        for item in &spelled {
            packing_uses[item.0] += 1;
        }
        let packing = Code::new(&packing_uses);

        bits.put(block.len(), 16);
        put_short_code(&mut bits, &packing, &packing_uses, 5, true);
        bits.put(count.unwrap_or(0), 9);
        if count.is_none() {
            let only = main_uses.iter().position(|&n| n > 0).expect("a symbol");
            bits.put(only, 9);
        }
        for (symbol, extra, n) in spelled {
            packing.put(&mut bits, symbol);
            bits.put(extra, n);
        }
        put_short_code(&mut bits, &distances, &distance_uses, count_bits, false);
        for token in block {
            match *token {
                Token::Literal(byte) => main.put(&mut bits, byte.into()),
                Token::Match(length, back) => {
                    main.put(&mut bits, 253 + length);
                    let symbol = distance_symbol(back);
                    distances.put(&mut bits, symbol);
                    let low = symbol.saturating_sub(1);
                    bits.put(back & ((1 << low) - 1), low as u32);
                }
            }
        }
    }
    bits.out
}

/// Pack as `-lh1-`, with an adaptive tree kept as plain lists.
pub fn pack_lh1(data: &[u8]) -> Vec<u8> {
    const SYMBOLS: usize = 314;
    const ROOT: usize = SYMBOLS * 2 - 2;
    #[derive(Clone, Copy)]
    enum Node {
        Leaf(usize),
        /// The first of two children side by side.
        Branch(usize),
    }

    /// Join the lowest pairs until one node is left.
    fn grow(leaves: Vec<(usize, Node)>) -> Vec<(usize, Node)> {
        let mut nodes = leaves;
        let mut pair = 0;
        while pair + 1 < nodes.len() {
            let uses = nodes[pair].0 + nodes[pair + 1].0;
            let mut at = nodes.len();
            while nodes[at - 1].0 > uses {
                at -= 1;
            }
            nodes.insert(at, (uses, Node::Branch(pair)));
            pair += 2;
        }
        nodes
    }

    let mut distance_lengths = Vec::new();
    for (length, count) in [(3, 1), (4, 3), (5, 8), (6, 12), (7, 24), (8, 16)] {
        distance_lengths.extend(vec![length; count]);
    }
    let distances = Code {
        codes: codes(&distance_lengths),
        lengths: distance_lengths,
    };
    let find = |nodes: &[(usize, Node)], symbol| {
        nodes
            .iter()
            .position(|n| matches!(n.1, Node::Leaf(s) if s == symbol))
            .expect("every symbol has a leaf")
    };
    let parent = |nodes: &[(usize, Node)], child| {
        nodes
            .iter()
            .position(|n| matches!(n.1, Node::Branch(c) if c == child & !1))
            .expect("every node has a parent")
    };

    let mut nodes = grow((0..SYMBOLS).map(|s| (1, Node::Leaf(s))).collect());
    let mut bits = Bits::default();
    for token in tokens(data, 4096, 60) {
        let symbol = match token {
            Token::Literal(byte) => byte.into(),
            Token::Match(length, _) => 253 + length,
        };
        let mut path = Vec::new();
        let mut node = find(&nodes, symbol);
        while node != ROOT {
            path.push(node & 1);
            node = parent(&nodes, node);
        }
        for bit in path.into_iter().rev() {
            bits.put(bit, 1);
        }
        if nodes[ROOT].0 == 0x8000 {
            nodes.retain(|n| matches!(n.1, Node::Leaf(_)));
            for node in &mut nodes {
                node.0 = node.0.div_ceil(2);
            }
            nodes = grow(nodes);
        }
        let mut node = find(&nodes, symbol);
        loop {
            let uses = nodes[node].0;
            let last = nodes.iter().rposition(|n| n.0 == uses).expect("itself");
            nodes.swap(node, last);
            nodes[last].0 += 1;
            if last == ROOT {
                break;
            }
            node = parent(&nodes, last);
        }
        if let Token::Match(_, back) = token {
            distances.put(&mut bits, back >> 6);
            bits.put(back & 63, 6);
        }
    }
    bits.out
}

/// Pack with the method an ID names.
pub fn pack(id: &str, data: &[u8]) -> Vec<u8> {
    match id {
        "-lh0-" | "-lhd-" => data.to_vec(),
        "-lh1-" => pack_lh1(data),
        "-lh4-" => pack_lh5(data, 1 << 12),
        "-lh5-" => pack_lh5(data, 1 << 13),
        "-lh6-" => pack_lh5(data, 1 << 15),
        "-lh7-" => pack_lh5(data, 1 << 16),
        other => panic!("can't pack {other}"),
    }
}

/// One archived file: a header of the given level, then the packed data. The
/// name may hold a folder, with `/` after it.
pub fn member(level: u8, id: &str, name: &str, data: &[u8]) -> Vec<u8> {
    let packed = pack(id, data);
    let (folder, file) = name.rsplit_once('/').unwrap_or(("", name));
    let mut extended: Vec<Vec<u8>> = Vec::new();
    if level > 0 && !folder.is_empty() {
        let folder = folder.replace('/', "\u{1}") + "\u{1}";
        let folder: Vec<u8> = folder
            .bytes()
            .map(|b| if b == 1 { 0xFF } else { b })
            .collect();
        extended.push([vec![2], folder].concat());
    }
    if level == 2 {
        extended.push([&[1], file.as_bytes()].concat());
        extended.push(vec![0, 0, 0]);
    }
    // Each block ends with the size of the next, so the first size goes ahead.
    let mut chain = Vec::new();
    for block in &extended {
        chain.extend((block.len() as u16 + 2).to_le_bytes());
        chain.extend(block);
    }
    chain.extend([0, 0]);

    let mut fixed = id.as_bytes().to_vec();
    let skip = if level == 1 { chain.len() - 2 } else { 0 };
    fixed.extend((packed.len() as u32 + skip as u32).to_le_bytes());
    fixed.extend((data.len() as u32).to_le_bytes());
    // 12:34:56 on 7 June 1991, or that moment in UTC.
    if level == 2 {
        fixed.extend(676_298_096u32.to_le_bytes());
    } else {
        fixed.extend((12u16 << 11 | 34 << 5 | 28).to_le_bytes());
        fixed.extend((11u16 << 9 | 6 << 5 | 7).to_le_bytes());
    }
    fixed.extend([0x20, level]);
    if level < 2 {
        let name = if level == 0 { name } else { file };
        fixed.push(name.len() as u8);
        fixed.extend(name.bytes());
    }
    fixed.extend(crc16(data).to_le_bytes());
    let mut out;
    if level == 2 {
        fixed.push(b'A');
        fixed.extend(chain);
        out = (fixed.len() as u16 + 2).to_le_bytes().to_vec();
        out.extend(fixed);
        // The header's CRC is the last extended header, before the final size.
        let at = out.len() - 4;
        let crc = crc16(&out);
        out[at..at + 2].copy_from_slice(&crc.to_le_bytes());
    } else {
        if level == 1 {
            fixed.push(b'A');
            fixed.extend(&chain[..2]);
        }
        let sum = fixed.iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
        out = vec![fixed.len() as u8, sum];
        out.extend(fixed);
        if level == 1 {
            out.extend(&chain[2..]);
        }
    }
    out.extend(packed);
    out
}

/// Files that between them reach every part of the unpackers.
pub fn samples() -> Vec<(&'static str, Vec<u8>)> {
    let mut x = 0x2545_F491u32;
    let mut random = move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    let noise: Vec<u8> = (0..70_000).map(|_| (random() >> 11) as u8).collect();
    let words = [
        "paula ", "blitter ", "copper ", "denise\n", "agnus ", "gary, ",
    ];
    let text: String = (0..30_000)
        .map(|_| words[random() as usize % words.len()])
        .collect();
    // Doubling counts give the longest codes.
    let skewed: Vec<u8> = (0..60_000)
        .map(|_| random().trailing_zeros() as u8)
        .collect();
    let far = [&noise[..40_000], &noise[..500], &noise[5_000..9_000]].concat();
    vec![
        ("empty", Vec::new()),
        ("one", b"x".to_vec()),
        ("spaces", vec![b' '; 700]),
        ("zeros", vec![0; 100_000]),
        ("noise", noise),
        ("text", text.into_bytes()),
        ("skewed", skewed),
        ("far", far),
    ]
}
