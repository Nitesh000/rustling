mod check;
mod course;
mod dev;

use anyhow::Result;

fn main() -> Result<()> {
    let c = course::Course::find()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["dev", "verify", ..] => {
            let only = args.iter().any(|a| a == "--solutions");
            let f: Vec<_> = args[2..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
            dev::verify(&c, &f, only)
        }
        ["dev", "snapshot"] => dev::snapshot(&c, false),
        _ => anyhow::bail!("only `dev verify` works so far"),
    }
}
