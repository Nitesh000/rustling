//! Rustling: learn Rust by repairing small programs, in your own editor.

mod check;
mod cli;
mod course;
mod dev;
mod diff;
mod doctor;
mod editor;
mod explain;
mod logo;
mod shots;
mod site;
mod state;
mod tui;
mod ui;

fn main() -> std::process::ExitCode {
    cli::main()
}
