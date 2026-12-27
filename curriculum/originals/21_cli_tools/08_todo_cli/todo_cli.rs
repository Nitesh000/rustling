// todo_cli: A tool that you would use
//
// Time for a complete program, with everything that this chapter and the last
// one showed: clap for the arguments, serde for the file, anyhow for errors.
//
//     $ todo_cli add buy milk            words don't need quotes
//     added 1: buy milk
//     $ todo_cli add call Ada
//     added 2: call Ada
//     $ todo_cli done 1
//     done 1: buy milk
//     $ todo_cli list                    only the open ones
//     2 [ ] call Ada
//     $ todo_cli list --all
//     1 [x] buy milk
//     2 [ ] call Ada
//     $ todo_cli remove 2
//     removed 2: call Ada
//
// The rules:
// - The list is in the file from `--file <PATH>`, or from the variable
//   TODO_FILE, or in todo.json. If there is no file, the list is empty.
// - `list --json` prints the same items as JSON, for other programs:
//   [{"id":2,"text":"call Ada","done":false}]
// - An id is never used again, not even if the item with the highest one was
//   removed. Somebody may have written it down.
// - Errors go to stderr, with exit code 1. An unknown id is an error.
// - A broken file is an error that names the file, and the file must stay as it
//   is. Its owner may still be able to repair it.
// - Never write directly into the file: if the program is killed in the middle,
//   the list is gone. Write a new file next to it, then rename that one.
//   `tempfile::NamedTempFile` has `new_in` and `persist` for this.
//
// YOUR TASK: write it. The tests start the program like a user would.
//
// Check it:  cargo run -- check todo_cli
// Stuck?     cargo run -- hint todo_cli

use anyhow::Result;

fn main() -> Result<()> {
    todo!("parse the arguments, load the list, change it, save it")
}
