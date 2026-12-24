mod block_entities;
mod blocks;
mod catalog;
mod compare;
mod entities;
mod import;
mod original;
mod pack;
mod region;
mod unchanged;

use std::{env, path::Path, process::ExitCode};

use eyre::{Result, bail};

const USAGE: &str = "usage: map-tool pack BLOCKS_JSON WORLD | import WORLD NEW_WORLD | compare BLOCKS_JSON WORLD DUMP | unchanged DUMP DUMP";

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error:?}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["pack", blocks, world] => pack::write(Path::new(blocks), Path::new(world)).map(|()| true),
        ["import", world, target] => {
            import::run(Path::new(world), Path::new(target)).map(|()| true)
        }
        ["compare", blocks, world, dump] => {
            compare::run(Path::new(blocks), Path::new(world), Path::new(dump))
        }
        ["unchanged", before, after] => unchanged::run(Path::new(before), Path::new(after)),
        _ => bail!(USAGE),
    }
}
