use std::{
    fs,
    io::Write as _,
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    time::Duration,
};

use eyre::{Result, WrapErr, bail, eyre};
use tokio::time::{Instant, sleep};

const LOG_FILE: &str = "server.log";
const PLUGIN_DIR: &str = "plugins";
const CONFIG_FILE: &str = "pumpkin.toml";
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const START_TIMEOUT: Duration = Duration::from_secs(120);
const STOP_TIMEOUT: Duration = Duration::from_secs(30);

pub struct TestServer {
    child: Child,
    stdin: ChildStdin,
    log_path: std::path::PathBuf,
    address: String,
}

impl TestServer {
    /** Starts Pumpkin with a fresh world in `dir` and waits until it accepts connections. */
    pub async fn start(binary: &Path, dir: &Path, port: u16) -> Result<Self> {
        Self::start_with_plugins(binary, dir, port, &[]).await
    }

    pub async fn start_with_plugins(
        binary: &Path,
        dir: &Path,
        port: u16,
        plugins: &[&Path],
    ) -> Result<Self> {
        let address = format!("127.0.0.1:{port}");
        Self::start_configured(binary, dir, &address, plugins, &config(&address)).await
    }

    /** The configuration has to name the same address. */
    pub async fn start_configured(
        binary: &Path,
        dir: &Path,
        address: &str,
        plugins: &[&Path],
        config: &str,
    ) -> Result<Self> {
        if dir.exists() {
            fs::remove_dir_all(dir)?;
        }
        install_plugins(&dir.join(PLUGIN_DIR), plugins)?;
        fs::write(dir.join(CONFIG_FILE), config)?;

        let log_path = dir.join(LOG_FILE);
        let log = fs::File::create(&log_path)?;
        let binary = binary
            .canonicalize()
            .wrap_err_with(|| format!("no Pumpkin binary at {}", binary.display()))?;
        let mut child = Command::new(binary)
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        let stdin = child.stdin.take().ok_or_else(|| eyre!("no stdin"))?;
        let mut server = Self {
            child,
            stdin,
            log_path,
            address: address.to_owned(),
        };
        server.wait_until_ready().await?;
        Ok(server)
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    /** Where the server keeps its files. */
    pub fn dir(&self) -> &Path {
        self.log_path.parent().unwrap_or(&self.log_path)
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn command(&mut self, command: &str) -> Result<()> {
        writeln!(self.stdin, "{command}")?;
        self.stdin.flush()?;
        Ok(())
    }

    /** Runs a command and returns the first new log line that `parse` accepts. */
    pub async fn query<T>(
        &mut self,
        command: &str,
        timeout: Duration,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<T> {
        let offset = self.log()?.len();
        self.command(command)?;
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(value) = self.log()?[offset..].lines().find_map(&parse) {
                return Ok(value);
            }
            if Instant::now() > deadline {
                bail!("no answer to `{command}`:\n{}", &self.log()?[offset..]);
            }
            sleep(POLL_INTERVAL).await;
        }
    }

    pub async fn stop(mut self) -> Result<()> {
        self.command("stop")?;
        let deadline = Instant::now() + STOP_TIMEOUT;
        while self.child.try_wait()?.is_none() {
            if Instant::now() > deadline {
                bail!("server did not stop within {STOP_TIMEOUT:?}");
            }
            sleep(POLL_INTERVAL).await;
        }
        Ok(())
    }

    pub fn log(&self) -> Result<String> {
        Ok(String::from_utf8_lossy(&fs::read(&self.log_path)?).into_owned())
    }

    async fn wait_until_ready(&mut self) -> Result<()> {
        let deadline = Instant::now() + START_TIMEOUT;
        while tokio::net::TcpStream::connect(&self.address).await.is_err() {
            if let Some(status) = self.child.try_wait()? {
                bail!("server exited with {status}:\n{}", self.log()?);
            }
            if Instant::now() > deadline {
                bail!("server not ready after {START_TIMEOUT:?}");
            }
            sleep(POLL_INTERVAL).await;
        }
        Ok(())
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn install_plugins(dir: &Path, plugins: &[&Path]) -> Result<()> {
    fs::create_dir_all(dir)?;
    for plugin in plugins {
        let name = plugin
            .file_name()
            .ok_or_else(|| eyre!("{} is not a file", plugin.display()))?;
        fs::copy(plugin, dir.join(name))
            .wrap_err_with(|| format!("no plugin at {}", plugin.display()))?;
    }
    Ok(())
}

fn config(address: &str) -> String {
    format!(
        r#"seed = "1"
default_difficulty = "Normal"
allow_nether = false
allow_end = false
spawn_protection = 0

[telemetry]
enabled = false

[update_checker]
enabled = false

[plugins]
ask_permission_confirmation = false

[logging]
color = false

[commands]
use_tty = false

[networking.lan_broadcast]
enabled = false

[networking.bedrock]
enabled = false

[networking.java]
address = "{address}"
online_mode = false
encryption = false
view_distance = 8
simulation_distance = 8
"#
    )
}
