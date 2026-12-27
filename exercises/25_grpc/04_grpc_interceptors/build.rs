// Turns vault.proto into Rust code before the exercise is compiled. Usually this
// needs the program `protoc`. The crate `protox` does the same in Rust.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=vault.proto");
    let descriptions = protox::compile(["vault.proto"], ["."])?;
    tonic_prost_build::compile_fds(descriptions)?;
    Ok(())
}
