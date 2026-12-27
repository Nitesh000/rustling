// b_tree: How databases find a row
//
// An index in PostgreSQL or SQLite is a B-tree. It is like a binary search
// tree, but each node has many entries, because reading one large block from
// the disk costs as much as reading a small one. With 100 entries in a node,
// a million rows are only three or four steps away.
//
//                  [ 30        60 ]
//                 /       |       \
//          [10 20]    [40 50]    [70 80 90]
//
// Child i holds everything between entry i-1 and entry i. All leaves have the
// same depth. That works because the tree grows at the top:
//
// - A new entry always goes into a leaf.
// - A node with more than `MAX_ENTRIES` is split. Its middle entry moves up to
//   the parent, between the two halves. Then the parent may be too full.
// - If the root is split, a new root with one entry is put on top.
//
// YOUR TASK: write `get`, `insert` and `range`. Search inside a node with a
// binary search.
//
// Check it:  cargo run -- check b_tree
// Stuck?     cargo run -- hint b_tree

/// Real databases have hundreds. A small number shows mistakes earlier.
pub const MAX_ENTRIES: usize = 7;

#[derive(Debug)]
pub struct Node<K, V> {
    /// Sorted by key.
    pub entries: Vec<(K, V)>,
    /// Empty in a leaf. Otherwise one more than `entries`.
    pub children: Vec<Node<K, V>>,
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
        let _ = key;
        todo!("go down from the root")
    }

    /// Stores a value and returns the old one, if there was one.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let _ = (key, value);
        todo!("insert into a leaf, and split nodes that are too full")
    }

    /// Returns the entries with `from <= key < to`, in order. It doesn't look
    /// at parts of the tree that are outside.
    pub fn range(&self, from: &K, to: &K) -> Vec<(&K, &V)> {
        let _ = (from, to);
        todo!("visit the nodes between from and to")
    }
}
