// paths: Paths are not strings (one possible solution)

use std::path::{Component, Path, PathBuf};

/// The name of the backup: `data.tar.gz` becomes `data.tar.gz.bak`.
pub fn backup_name(path: &Path) -> PathBuf {
    // An `OsString` can hold any name that the system allows, even one that is
    // not valid text. `format!` with `display()` would damage such names.
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// True for .jpg, .jpeg and .png, in capital or small letters.
pub fn is_image(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        ["jpg", "jpeg", "png"].iter().any(|image| ext.eq_ignore_ascii_case(image))
    })
}

/// Finds the file that a user asked for below `root`. Returns `None` if the
/// request could lead out of `root`, or if it names no file at all.
pub fn resolve(root: &Path, request: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    let mut names = 0;
    for part in Path::new(request).components() {
        match part {
            Component::Normal(name) => {
                path.push(name);
                names += 1;
            }
            Component::CurDir => {}
            // `..`, a leading `/`, and drives such as `C:`. A list of what is
            // allowed is safer than a list of what is forbidden.
            _ => return None,
        }
    }
    (names > 0).then_some(path)
}
