use integration_tests::Stock;
use tempfile::TempDir;

/// A shop in a temporary folder. The folder disappears together with this value.
pub struct Shop {
    dir: TempDir,
}

impl Shop {
    pub fn new() -> Shop {
        Shop { dir: tempfile::tempdir().unwrap() }
    }

    /// Opens the stock file of this shop, as a freshly started program would.
    pub fn open(&self) -> Stock {
        // `unwrap` is fine in a test: a panic is how a test reports a problem.
        Stock::open(&self.dir.path().join("stock.txt")).unwrap()
    }
}
