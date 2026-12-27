// commands: Undo and redo (one possible solution)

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

/// The key idea: applying a command returns the command that undoes it. An
/// insertion is undone by a deletion, and a deletion by an insertion of what was
/// there. So there is no second set of functions for undoing.
fn apply(text: &mut String, command: Command) -> Result<Command, InvalidPosition> {
    match command {
        Command::Insert { at, text: new } => {
            // Also false if `at` is behind the end.
            if !text.is_char_boundary(at) {
                return Err(InvalidPosition);
            }
            text.insert_str(at, &new);
            Ok(Command::Delete { range: at..at + new.len() })
        }
        Command::Delete { range } => {
            // `get` checks everything at once: order, length, whole characters.
            let old = text.get(range.clone()).ok_or(InvalidPosition)?.to_string();
            text.replace_range(range.clone(), "");
            Ok(Command::Insert { at: range.start, text: old })
        }
        Command::Group(commands) => {
            let mut inverse = Vec::new();
            let mut failed = false;
            for command in commands {
                match apply(text, command) {
                    Ok(undo) => inverse.push(undo),
                    Err(InvalidPosition) => {
                        failed = true;
                        break;
                    }
                }
            }
            // The last change has to be undone first.
            inverse.reverse();
            if failed {
                apply(text, Command::Group(inverse))?;
                return Err(InvalidPosition);
            }
            Ok(Command::Group(inverse))
        }
    }
}

#[derive(Default)]
pub struct Editor {
    text: String,
    /// Each of these takes one step back.
    undo: Vec<Command>,
    /// Each of these does one undone step again.
    redo: Vec<Command>,
}

impl Editor {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Does something new.
    pub fn execute(&mut self, command: Command) -> Result<(), InvalidPosition> {
        // With an error we leave here, and the history stays as it was.
        let inverse = apply(&mut self.text, command)?;
        self.undo.push(inverse);
        self.redo.clear();
        Ok(())
    }

    /// Takes the last step back. `false` if there is none.
    pub fn undo(&mut self) -> bool {
        step(&mut self.text, &mut self.undo, &mut self.redo)
    }

    /// Does the last undone step again. `false` if there is none.
    pub fn redo(&mut self) -> bool {
        step(&mut self.text, &mut self.redo, &mut self.undo)
    }
}

/// Applies the last command of `from`. Its inverse goes to `to`.
fn step(text: &mut String, from: &mut Vec<Command>, to: &mut Vec<Command>) -> bool {
    let Some(command) = from.pop() else {
        return false;
    };
    let inverse = apply(text, command).expect("the text is the same as when this was recorded");
    to.push(inverse);
    true
}
