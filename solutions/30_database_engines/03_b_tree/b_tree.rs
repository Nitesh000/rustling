// b_tree: How databases find a row (one possible solution)

/// Real databases have hundreds. A small number shows mistakes earlier.
pub const MAX_ENTRIES: usize = 7;

#[derive(Debug)]
pub struct Node<K, V> {
    /// Sorted by key.
    pub entries: Vec<(K, V)>,
    /// Empty in a leaf. Otherwise one more than `entries`.
    pub children: Vec<Node<K, V>>,
}

/// The upper half of a node that was split, and the entry between the halves.
struct Split<K, V> {
    middle: (K, V),
    right: Node<K, V>,
}

impl<K: Ord, V> Node<K, V> {
    /// `Ok(i)`: entry i has this key. `Err(i)`: it can only be in child i.
    fn find(&self, key: &K) -> Result<usize, usize> {
        self.entries.binary_search_by(|(k, _)| k.cmp(key))
    }

    fn insert(&mut self, key: K, value: V) -> (Option<V>, Option<Split<K, V>>) {
        let i = match self.find(&key) {
            Ok(i) => return (Some(std::mem::replace(&mut self.entries[i].1, value)), None),
            Err(i) => i,
        };
        if self.children.is_empty() {
            self.entries.insert(i, (key, value));
        } else {
            let (old, split) = self.children[i].insert(key, value);
            let Some(Split { middle, right }) = split else { return (old, None) };
            // The left half stays child i. The right half goes behind it.
            self.entries.insert(i, middle);
            self.children.insert(i + 1, right);
        }
        (None, self.split_if_full())
    }

    fn split_if_full(&mut self) -> Option<Split<K, V>> {
        if self.entries.len() <= MAX_ENTRIES {
            return None;
        }
        let half = self.entries.len() / 2;
        let entries = self.entries.split_off(half + 1);
        let middle = self.entries.pop()?;
        // An inner node keeps one child more than it has entries.
        let children = if self.children.is_empty() { vec![] } else { self.children.split_off(half + 1) };
        Some(Split { middle, right: Node { entries, children } })
    }

    fn collect<'a>(&'a self, from: &K, to: &K, out: &mut Vec<(&'a K, &'a V)>) {
        // Everything before `start` is smaller than `from`, children too.
        let start = self.entries.partition_point(|(k, _)| k < from);
        for i in start..=self.entries.len() {
            if let Some(child) = self.children.get(i) {
                child.collect(from, to, out);
            }
            match self.entries.get(i) {
                Some((k, v)) if k < to => out.push((k, v)),
                _ => return,
            }
        }
    }
}

#[derive(Debug)]
pub struct BTree<K, V> {
    root: Node<K, V>,
}

impl<K: Ord, V> Default for BTree<K, V> {
    fn default() -> Self {
        BTree { root: Node { entries: vec![], children: vec![] } }
    }
}

impl<K: Ord, V> BTree<K, V> {
    pub fn root(&self) -> &Node<K, V> {
        &self.root
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut node = &self.root;
        loop {
            match node.find(key) {
                Ok(i) => return Some(&node.entries[i].1),
                Err(i) => node = node.children.get(i)?, // a leaf has no children
            }
        }
    }

    /// Stores a value and returns the old one, if there was one.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (old, split) = self.root.insert(key, value);
        if let Some(Split { middle, right }) = split {
            // The only place where the tree gets deeper, for all leaves at once.
            let new_root = Node { entries: vec![middle], children: vec![] };
            let left = std::mem::replace(&mut self.root, new_root);
            self.root.children = vec![left, right];
        }
        old
    }

    /// Returns the entries with `from <= key < to`, in order. It doesn't look
    /// at parts of the tree that are outside.
    pub fn range(&self, from: &K, to: &K) -> Vec<(&K, &V)> {
        let mut out = Vec::new();
        self.root.collect(from, to, &mut out);
        out
    }
}
