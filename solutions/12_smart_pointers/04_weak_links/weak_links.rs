// weak_links: The folder that never goes away (one possible solution)

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Folder {
    pub name: String,
    // Knows the parent, but doesn't own it. With an `Rc` here, parent and
    // child would keep each other alive for ever.
    parent: RefCell<Weak<Folder>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    pub fn new(name: &str) -> Rc<Folder> {
        Rc::new(Folder {
            name: name.to_string(),
            // An empty Weak: `upgrade` always returns None. So there is no need
            // for an Option around it.
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    /// Puts `child` into `parent`.
    pub fn add(parent: &Rc<Folder>, child: Rc<Folder>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }

    /// The folder around this one, or `None` if there is none (any more).
    pub fn parent(&self) -> Option<Rc<Folder>> {
        // While the caller holds this Rc, the parent can't disappear.
        self.parent.borrow().upgrade()
    }

    /// All names from the top down to this folder: "home/ada/music".
    pub fn path(&self) -> String {
        match self.parent() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }

    pub fn child(&self, name: &str) -> Option<Rc<Folder>> {
        self.children.borrow().iter().find(|child| child.name == name).cloned()
    }
}
