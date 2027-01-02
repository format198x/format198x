//! Deep mode's codes, which change with every symbol.
//!
//! This is the adaptive Huffman tree of LZHUF, by Haruyasu Yoshizaki. Nodes are kept in
//! order of how often they were used, so a busier symbol moves towards the root and gets a
//! shorter code.

use crate::bits::{Bits, Damaged};

/// 256 bytes, and counts from 3 to 60.
const SYMBOLS: usize = 314;
const NODES: usize = SYMBOLS * 2 - 1;
const ROOT: usize = NODES - 1;
/// Uses are halved when the root reaches this.
const MOST_USES: u16 = 0x8000;

pub(crate) struct Tree {
    /// How often each node was used, ending with a sentinel no node can pass.
    uses: [u16; NODES + 1],
    /// A node's first child, whose sibling is next to it. From `NODES` up, a symbol.
    child: [usize; NODES],
    /// The parent of each node, then the leaf of each symbol.
    parent: [usize; NODES + SYMBOLS],
}

impl Tree {
    pub(crate) fn new() -> Self {
        let mut tree = Self {
            uses: [u16::MAX; NODES + 1],
            child: [0; NODES],
            parent: [0; NODES + SYMBOLS],
        };
        for symbol in 0..SYMBOLS {
            tree.uses[symbol] = 1;
            tree.child[symbol] = symbol + NODES;
        }
        for (pair, node) in (SYMBOLS..NODES).enumerate() {
            tree.uses[node] = tree.uses[pair * 2] + tree.uses[pair * 2 + 1];
            tree.child[node] = pair * 2;
        }
        tree.link_parents();
        tree
    }

    pub(crate) fn decode(&mut self, bits: &mut Bits<'_>) -> Result<u16, Damaged> {
        let mut node = self.child[ROOT];
        while node < NODES {
            node = self.child[node + usize::from(bits.bit()?)];
        }
        let symbol = node - NODES;
        self.count(symbol);
        Ok(symbol as u16)
    }

    /// Counts one more use of a symbol, and of every node above it.
    fn count(&mut self, symbol: usize) {
        if self.uses[ROOT] == MOST_USES {
            self.halve();
        }
        let mut node = self.parent[symbol + NODES];
        loop {
            self.uses[node] += 1;
            let uses = self.uses[node];
            if uses > self.uses[node + 1] {
                // Swap with the last node used less than this one, to keep them in order.
                let mut last = node + 1;
                while uses > self.uses[last + 1] {
                    last += 1;
                }
                self.uses.swap(node, last);
                self.child.swap(node, last);
                self.link(node);
                self.link(last);
                node = last;
            }
            if node == ROOT {
                break;
            }
            node = self.parent[node];
        }
    }

    /// Halves every symbol's uses, and builds the tree again.
    fn halve(&mut self) {
        let mut leaves = 0;
        for node in 0..NODES {
            if self.child[node] >= NODES {
                self.uses[leaves] = self.uses[node].div_ceil(2);
                self.child[leaves] = self.child[node];
                leaves += 1;
            }
        }
        for (pair, end) in (SYMBOLS..NODES).enumerate() {
            let uses = self.uses[pair * 2] + self.uses[pair * 2 + 1];
            let place = self.uses[..end].partition_point(|&other| other <= uses);
            self.uses.copy_within(place..end, place + 1);
            self.uses[place] = uses;
            self.child.copy_within(place..end, place + 1);
            self.child[place] = pair * 2;
        }
        self.link_parents();
    }

    fn link_parents(&mut self) {
        for node in 0..NODES {
            self.link(node);
        }
    }

    /// Points a node's children, or its symbol, back at it.
    fn link(&mut self, node: usize) {
        let child = self.child[node];
        self.parent[child] = node;
        if child < NODES {
            self.parent[child + 1] = node;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disk in Deep mode can use one tree throughout, so its counts are halved many times.
    #[test]
    fn the_tree_stays_in_order_when_its_counts_are_halved() {
        let mut seed = 1_u32;
        let data: Vec<u8> = (0..200_000)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 24) as u8
            })
            .collect();
        let mut bits = Bits::new(&data);
        let mut tree = Tree::new();
        let mut halved = 0;
        let mut before = 0;
        while tree.decode(&mut bits).is_ok() {
            halved += u32::from(tree.uses[ROOT] < before);
            before = tree.uses[ROOT];
        }
        assert!(halved > 2);
        assert!(tree.uses.is_sorted());
        let leaves = (0..NODES).filter(|&node| tree.child[node] >= NODES);
        let uses: u16 = leaves.map(|leaf| tree.uses[leaf]).sum();
        assert_eq!(uses, tree.uses[ROOT]);
    }
}
