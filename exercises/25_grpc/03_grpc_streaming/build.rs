// Turns prices.proto into Rust code before the exercise is compiled. Usually this
// needs the program `protoc`. The crate `protox` does the same in Rust.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=prices.proto");
    let descriptions = protox::compile(["prices.proto"], ["."])?;
    tonic_prost_build::compile_fds(descriptions)?;
    Ok(())
}
