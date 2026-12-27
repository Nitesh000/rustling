use std::path::{Path, PathBuf};

use paths::{backup_name, is_image, resolve};

#[test]
fn a_backup_keeps_the_whole_name() {
    let folder = Path::new("home").join("ana.v2");
    assert_eq!(backup_name(&folder.join("data.tar.gz")), folder.join("data.tar.gz.bak"));
    assert_eq!(backup_name(&folder.join("README")), folder.join("README.bak"));
    assert_eq!(
        backup_name(Path::new("report.txt")),
        PathBuf::from("report.txt.bak"),
        "report.txt and report.pdf would get the same backup",
    );
}

#[test]
fn images_are_recognized_by_their_extension() {
    for name in ["a.jpg", "b.jpeg", "c.png", "d.PNG", "photos/e.v2.Jpg"] {
        assert!(is_image(Path::new(name)), "{name} is an image");
    }
    for name in ["jpg", "my_png", "a.jpg.txt", "photos.png/notes", ".png", "a.svg"] {
        assert!(!is_image(Path::new(name)), "{name} is not an image");
    }
}

#[test]
fn normal_requests_stay_below_the_root() {
    let root = Path::new("srv");
    let cat = root.join("photos").join("cat.jpg");
    assert_eq!(resolve(root, "photos/cat.jpg"), Some(cat.clone()));
    assert_eq!(resolve(root, "./photos/./cat.jpg"), Some(cat), "`.` changes nothing");
    assert_eq!(resolve(root, "a..b"), Some(root.join("a..b")), "dots in a name are harmless");
}

#[test]
fn nobody_gets_out() {
    let root = Path::new("srv");
    for request in ["../secret", "photos/../../secret", "..", "/etc/passwd", "/"] {
        assert_eq!(resolve(root, request), None, "{request:?} leads out of the folder");
    }
}

#[cfg(windows)]
#[test]
fn nobody_gets_out_on_windows() {
    let root = Path::new("srv");
    for request in [r"C:\secret", r"C:secret", r"..\secret", r"\\server\share"] {
        assert_eq!(resolve(root, request), None, "{request:?} leads out of the folder");
    }
}

#[test]
fn an_empty_request_names_no_file() {
    assert_eq!(resolve(Path::new("srv"), ""), None);
    assert_eq!(resolve(Path::new("srv"), "."), None);
}
