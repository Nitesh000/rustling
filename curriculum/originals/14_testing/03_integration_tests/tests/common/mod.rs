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
        let file = self.dir.path().join("stock.txt");
        // TODO
        todo!("open the stock in {}", file.display())
    }
}
