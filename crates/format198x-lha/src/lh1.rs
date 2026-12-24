//! The `-lh1-` decompressor, the only packing LHarc wrote.
//!
//! Literals and match lengths use an adaptive Huffman tree, which starts
//! balanced and is reshaped after every symbol. The top six bits of a match
//! distance use a fixed code, and the low six are written as they are.

use crate::Error;
use crate::lzh::{Bits, Code, copy};
use alloc::vec::Vec;

/// Literals 0 to 255, then match lengths 3 to 60.
const SYMBOLS: usize = 256 + 58;
const NODES: usize = SYMBOLS * 2 - 1;
const ROOT: usize = NODES - 1;
/// Counts are halved when the root's reaches this.
const FULL: u16 = 0x8000;

/// How many of the 64 distance codes have each length, from 3 bits to 8.
const DISTANCE_COUNTS: [usize; 6] = [1, 3, 8, 12, 24, 16];

/// The tree, as nodes in order of count, lowest first and the root last.
/// Siblings are always side by side.
struct Tree {
    count: [u16; NODES],
    /// A branch's first child, or a leaf's symbol plus `NODES`.
    child: [u16; NODES],
    parent: [u16; NODES],
    /// Which node is each symbol's leaf.
    leaf: [u16; SYMBOLS],
}

impl Tree {
    fn new() -> Self {
        let mut tree = Self {
            count: [1; NODES],
            child: [0; NODES],
            parent: [0; NODES],
            leaf: [0; SYMBOLS],
        };
        for (child, leaf) in tree.child.iter_mut().zip(NODES..NODES + SYMBOLS) {
            *child = leaf as u16;
        }
        for node in SYMBOLS..NODES {
            let first = (node - SYMBOLS) * 2;
            tree.count[node] = tree.count[first] + tree.count[first + 1];
            tree.child[node] = first as u16;
        }
        tree.link();
        tree
    }

    /// Set every parent and leaf from the children.
    fn link(&mut self) {
        for node in 0..NODES {
            self.adopt(node);
        }
    }

    /// Point a node's children, or its symbol, back at it.
    fn adopt(&mut self, node: usize) {
        let child = usize::from(self.child[node]);
        if child >= NODES {
            self.leaf[child - NODES] = node as u16;
        } else {
            self.parent[child] = node as u16;
            self.parent[child + 1] = node as u16;
        }
    }

    fn read(&mut self, bits: &mut Bits<'_>) -> Result<usize, Error> {
        let mut node = ROOT;
        loop {
            let child = usize::from(self.child[node]);
            if child >= NODES {
                self.used(node);
                return Ok(child - NODES);
            }
            node = child + bits.take(1)?;
        }
    }

    /// Count one more use of a leaf, and restore the order.
    fn used(&mut self, leaf: usize) {
        let mut node = leaf;
        if self.count[ROOT] == FULL {
            let symbol = usize::from(self.child[leaf]) - NODES;
            self.halve();
            node = usize::from(self.leaf[symbol]);
        }
        loop {
            let count = self.count[node];
            // Trade places with the last node of the same count.
            let mut last = node;
            while last < ROOT && self.count[last + 1] == count {
                last += 1;
            }
            if last != node {
                self.child.swap(node, last);
                self.adopt(node);
                self.adopt(last);
            }
            self.count[last] = count + 1;
            if last == ROOT {
                return;
            }
            node = usize::from(self.parent[last]);
        }
    }

    /// Halve every leaf's count and build the tree again.
    fn halve(&mut self) {
        let mut leaves = 0;
        for node in 0..NODES {
            if usize::from(self.child[node]) >= NODES {
                self.count[leaves] = self.count[node].div_ceil(2);
                self.child[leaves] = self.child[node];
                leaves += 1;
            }
        }
        for (first, end) in (0..).step_by(2).zip(SYMBOLS..NODES) {
            let count = self.count[first] + self.count[first + 1];
            let at = self.count[..end].partition_point(|&c| c <= count);
            self.count.copy_within(at..end, at + 1);
            self.child.copy_within(at..end, at + 1);
            self.count[at] = count;
            self.child[at] = first as u16;
        }
        self.link();
    }
}

/// Unpack `packed` to exactly `size` bytes.
pub fn unpack(packed: &[u8], size: usize) -> Result<Vec<u8>, Error> {
    let mut lengths = [0u8; 64];
    let mut at = 0;
    for (count, length) in DISTANCE_COUNTS.into_iter().zip(3..) {
        lengths[at..at + count].fill(length);
        at += count;
    }
    let distances = Code::new(&lengths)?;
    let mut tree = Tree::new();
    let mut bits = Bits::new(packed);
    // The size is only a claim until the data bears it out.
    let mut out = Vec::with_capacity(size.min(1 << 20));
    while out.len() < size {
        let symbol = tree.read(&mut bits)?;
        if let Ok(literal) = u8::try_from(symbol) {
            out.push(literal);
            continue;
        }
        let length = symbol - 256 + 3;
        let back = (distances.read(&mut bits)? << 6) + bits.take(6)? + 1;
        if length > size - out.len() {
            return Err(Error::BadData);
        }
        copy(&mut out, back, length);
    }
    Ok(out)
}
