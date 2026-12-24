//! Starts, stops and disturbs the real services through the same scripts that people use.

use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use eyre::{Result, WrapErr, ensure, eyre};

use crate::world::TOKENS_IN_KIT;

const STAGE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const RUNTIME_VARIABLE: &str = "RUNTIME_DIR";

pub struct Stack {
    runtime: PathBuf,
}

impl Stack {
    /// Begins with empty levels and no figures.
    pub fn fresh() -> Result<Self> {
        let runtime = env::var_os(RUNTIME_VARIABLE).map_or_else(
            || Path::new(STAGE_DIR).join("../.runtime/etappe2"),
            PathBuf::from,
        );
        fs::create_dir_all(&runtime)?;
        let stack = Self {
            runtime: runtime.canonicalize()?,
        };
        stack.script("stop.sh", &["--reset"])?;
        stack.script("start.sh", &[])?;
        Ok(stack)
    }

    pub fn service(&self, action: &str, name: &str) -> Result<()> {
        self.script("service.sh", &[action, name])
    }

    pub fn end(&self) -> Result<()> {
        self.script("stop.sh", &[])
    }

    pub fn database(&self) -> PathBuf {
        self.runtime.join("figures.db")
    }

    /// Runs a command on the console of a level.
    pub fn command(&self, level: &str, command: &str) -> Result<()> {
        let console = self.runtime.join(level).join("console");
        let mut pipe = OpenOptions::new().read(true).write(true).open(console)?;
        writeln!(pipe, "{command}")?;
        Ok(())
    }

    /// Sends a signal, for example STOP and CONT to let a level lag.
    pub fn signal(&self, name: &str, signal: &str) -> Result<()> {
        let pid = fs::read_to_string(self.runtime.join(format!("{name}.pid")))?;
        run(Command::new("kill").args([&format!("-{signal}"), pid.trim()]))
    }

    fn script(&self, name: &str, arguments: &[&str]) -> Result<()> {
        let script = Path::new(STAGE_DIR).join("scripts").join(name);
        run(Command::new(script)
            .args(arguments)
            .env(RUNTIME_VARIABLE, &self.runtime)
            .env_remove("RUST_LOG")
            .env("TOKENS_IN_KIT", TOKENS_IN_KIT.to_string()))
    }
}

fn run(command: &mut Command) -> Result<()> {
    let output = command.output().wrap_err_with(|| format!("{command:?}"))?;
    let problem = || eyre!("{command:?}: {}", String::from_utf8_lossy(&output.stderr));
    ensure!(output.status.success(), problem());
    Ok(())
}
