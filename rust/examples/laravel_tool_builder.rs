//! Development entry point for the same deterministic Laravel builder as the CLI.
use anyhow::{bail, Result};
use std::path::Path;
fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args[0] == "--help" {
        println!("Experimental Laravel tool builder\nUsage: laravel_tool_builder --spec FILE [--emit NEW_DIRECTORY]\nDefault: print deterministic plan. Emit never modifies an existing directory or executes PHP.");
        return Ok(());
    }
    if !matches!(args.len(), 2 | 4)
        || args[0] != "--spec"
        || (args.len() == 4 && args[2] != "--emit")
    {
        bail!("invalid arguments; use --help")
    }
    tinybuilder::laravel_builder::execute(Path::new(&args[1]), args.get(3).map(Path::new))
}
