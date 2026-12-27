// weak_links: The folder that never goes away
//
// An `Rc` frees its value when the last owner is gone. But what if two values
// own each other? Then both counts stay above zero for ever, and the memory is
// lost. That is a leak. Rust doesn't prevent it, and it gives no warning.
//
// `Weak` is a link that doesn't count as an owner:
//
//     let weak = Rc::downgrade(&rc);
//     weak.upgrade()       // Some(Rc) while the value exists, then None
//
// The usual rule for trees: a parent owns its children, and a child only knows
// its parent.
//
// YOUR TASK: these folders work, but a program that opens and closes many of them
// needs more memory every day. Repair the type.
//
// Check it:  cargo run -- check weak_links
// Stuck?     cargo run -- hint weak_links

use std::cell::RefCell;
use std::rc::Rc;

pub struct Folder {
    pub name: String,
    parent: RefCell<Option<Rc<Folder>>>,
    children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    pub fn new(name: &str) -> Rc<Folder> {
        Rc::new(Folder {
            name: name.to_string(),
            parent: RefCell::new(None),
            children: RefCell::new(Vec::new()),
        })
    }

    /// Puts `child` into `parent`.
    pub fn add(parent: &Rc<Folder>, child: Rc<Folder>) {
        *child.parent.borrow_mut() = Some(Rc::clone(parent));
        parent.children.borrow_mut().push(child);
    }

    /// The folder around this one, or `None` if there is none (any more).
    pub fn parent(&self) -> Option<Rc<Folder>> {
        self.parent.borrow().clone()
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
