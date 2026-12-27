// commands: Undo and redo
//
// If every change is a value, a program can remember it, take it back, and do
// it again. Each command knows how to change the text AND how to undo that:
//
//     do:    apply the command, push it on the "done" list
//     undo:  pop from "done", revert it, push it on the "undone" list
//     redo:  pop from "undone", apply it, push it on "done"
//
// To undo a deletion, somebody must know what was deleted. And when the user
// types something new after an undo, the undone commands are gone for good: they
// belong to a text that doesn't exist any more.
//
// YOUR TASK: write the methods of `Editor`. Positions count bytes, like in
// every Rust string. A position that is too far, or in the middle of a
// character, is an error and changes nothing.
//
// Check it:  cargo run -- check commands
// Stuck?     cargo run -- hint commands

use std::ops::Range;

/// What the user wants.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Insert { at: usize, text: String },
    Delete { range: Range<usize> },
    /// Several commands that the user sees as one step. If one of them fails,
    /// none of them happens.
    Group(Vec<Command>),
}

#[derive(Debug, PartialEq)]
pub struct InvalidPosition;

#[derive(Default)]
pub struct Editor {
    text: String,
    // TODO: what was done, and what was undone
}

impl Editor {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Does something new.
    pub fn execute(&mut self, command: Command) -> Result<(), InvalidPosition> {
        // TODO
        todo!("do {command:?}")
    }

    /// Takes the last step back. `false` if there is none.
    pub fn undo(&mut self) -> bool {
        // TODO
        todo!()
    }

    /// Does the last undone step again. `false` if there is none.
    pub fn redo(&mut self) -> bool {
        // TODO
        todo!()
    }
}
