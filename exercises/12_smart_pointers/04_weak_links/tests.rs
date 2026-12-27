use std::rc::Rc;
use weak_links::Folder;

/// home/ada/music
fn home() -> Rc<Folder> {
    let home = Folder::new("home");
    let ada = Folder::new("ada");
    Folder::add(&home, Rc::clone(&ada));
    Folder::add(&ada, Folder::new("music"));
    home
}

#[test]
fn folders_know_their_children_and_their_parent() {
    let home = home();
    let ada = home.child("ada").expect("home contains ada");
    let music = ada.child("music").expect("a parent keeps its children alive");
    assert_eq!(music.path(), "home/ada/music");
    assert!(Rc::ptr_eq(&music.parent().unwrap(), &ada));
    assert!(home.parent().is_none());
    assert!(home.child("bob").is_none());
}

#[test]
fn closing_the_top_folder_frees_everything() {
    let home = home();
    let watch_home = Rc::downgrade(&home);
    let watch_music = Rc::downgrade(&home.child("ada").unwrap().child("music").unwrap());
    assert!(watch_music.upgrade().is_some());
    drop(home);
    assert!(watch_home.upgrade().is_none(), "nobody uses `home` any more, but it is still in memory: something owns it");
    assert!(watch_music.upgrade().is_none(), "the folders inside must go too");
}

#[test]
fn a_child_is_not_an_owner_of_its_parent() {
    let home = home();
    assert_eq!(Rc::strong_count(&home), 1, "only the variable `home` owns the top folder");
}

#[test]
fn a_child_can_outlive_its_parent() {
    let home = home();
    let ada = home.child("ada").unwrap();
    drop(home);
    assert!(ada.parent().is_none(), "the parent is gone");
    assert_eq!(ada.path(), "ada");
    assert_eq!(ada.child("music").unwrap().path(), "ada/music");
}
