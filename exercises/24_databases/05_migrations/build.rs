// Tells Cargo to build again when a migration is added or changed.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
