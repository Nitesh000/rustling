// args_env: Settings from outside (one possible solution)

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub port: u16,
    pub verbose: bool,
    pub folder: String,
}

impl Config {
    /// `args` starts with the name of the program. The error is a message for
    /// people. It names the argument or variable that is wrong.
    pub fn parse(
        args: impl IntoIterator<Item = String>,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<Config, String> {
        // `None` means "not given". A default at this point would hide whether
        // the user really asked for port 3000.
        let mut port = None;
        let mut verbose = false;
        let mut folder = None;

        let mut args = args.into_iter().skip(1);
        // `while let` and not `for`: the loop body takes values from `args` too.
        while let Some(arg) = args.next() {
            if arg == "--verbose" {
                verbose = true;
            } else if arg == "--port" {
                let value = args.next().ok_or("--port needs a value")?;
                port = Some(parse_port("--port", &value)?);
            } else if let Some(value) = arg.strip_prefix("--port=") {
                port = Some(parse_port("--port", value)?);
            } else if arg.starts_with('-') {
                return Err(format!("unknown argument {arg}"));
            } else if folder.is_some() {
                return Err(format!("only one folder is possible, but there is also {arg}"));
            } else {
                folder = Some(arg);
            }
        }

        let port = match (port, variable("PORT")) {
            (Some(port), _) => port,
            (None, Some(text)) => parse_port("the variable PORT", &text)?,
            (None, None) => 3000,
        };
        Ok(Config { port, verbose, folder: folder.unwrap_or_else(|| ".".to_string()) })
    }
}

fn parse_port(source: &str, text: &str) -> Result<u16, String> {
    text.parse().map_err(|_| format!("{source} must be a number from 0 to 65535, not {text:?}"))
}
