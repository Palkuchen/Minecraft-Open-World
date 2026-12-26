use std::{fs, fs::OpenOptions, io::Write as _, path::Path, path::PathBuf, time::Duration};

use eyre::{Result, bail};
use tokio::time::{Instant, sleep};

const POLL_INTERVAL: Duration = Duration::from_millis(50);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);

/** A level of a server that is already running, reached through its console pipe and its log. */
pub struct LiveLevel {
    console: PathBuf,
    log: PathBuf,
}

impl LiveLevel {
    pub fn new(runtime: &Path, name: &str) -> Self {
        Self {
            console: runtime.join(name).join("console"),
            log: runtime.join("logs").join(format!("{name}.log")),
        }
    }

    pub fn command(&self, command: &str) -> Result<()> {
        // Opened for reading too, because writing alone would wait forever without a server.
        let mut pipe = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.console)?;
        Ok(writeln!(pipe, "{command}")?)
    }

    pub async fn query<T>(&self, command: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T> {
        let offset = self.read_log()?.len();
        self.command(command)?;
        let deadline = Instant::now() + ANSWER_TIMEOUT;
        loop {
            let log = self.read_log()?;
            if let Some(value) = log[offset..].lines().find_map(&parse) {
                return Ok(value);
            }
            if Instant::now() > deadline {
                bail!("no answer to `{command}`:\n{}", &log[offset..]);
            }
            sleep(POLL_INTERVAL).await;
        }
    }

    pub async fn health_of(&self, selector: &str) -> Result<f64> {
        let command = format!("data get entity {selector} Health");
        self.query(&command, |line| {
            let (_, value) = line.rsplit_once("data: ")?;
            value.trim().trim_end_matches('f').parse().ok()
        })
        .await
    }

    fn read_log(&self) -> Result<String> {
        Ok(String::from_utf8_lossy(&fs::read(&self.log)?).into_owned())
    }
}
