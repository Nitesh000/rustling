// paths: Paths are not strings
//
// `Path` is to `PathBuf` what `str` is to `String`. Both know the rules of the
// operating system, so you never have to glue text together with "/":
//
//     let p = Path::new("photos").join("cat.jpeg");
//     p.file_name()      // Some("cat.jpeg")
//     p.file_stem()      // Some("cat")
//     p.extension()      // Some("jpeg")
//     p.parent()         // Some("photos")
//     p.components()     // the parts, one by one
//
// Two surprises. `with_extension` REPLACES the last extension. And if you
// `join` an absolute path, it replaces everything before it:
//
//     Path::new("/srv/files").join("/etc/passwd")     // "/etc/passwd"
//
// Together with `..` this lets attackers read any file of a careless server.
//
// YOUR TASK: the three functions work for normal input only. Repair them.
//
// Check it:  cargo run -- check paths
// Stuck?     cargo run -- hint paths

use std::path::{Path, PathBuf};

/// The name of the backup: `data.tar.gz` becomes `data.tar.gz.bak`.
pub fn backup_name(path: &Path) -> PathBuf {
    path.with_extension("bak")
}

/// True for .jpg, .jpeg and .png, in capital or small letters.
pub fn is_image(path: &Path) -> bool {
    let text = path.to_string_lossy();
    text.ends_with("jpg") || text.ends_with("jpeg") || text.ends_with("png")
}

/// Finds the file that a user asked for below `root`. Returns `None` if the
/// request could lead out of `root`, or if it names no file at all.
pub fn resolve(root: &Path, request: &str) -> Option<PathBuf> {
    Some(root.join(request))
}
