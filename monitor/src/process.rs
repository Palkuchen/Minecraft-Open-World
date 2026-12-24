//! Reads what the kernel knows about a process.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{
    error::{MonitorError, Result},
    machine::{boot_time, kib_field},
};

/// The kernel reports CPU time in this unit on every common platform.
pub const CLOCK_TICKS_PER_SECOND: f64 = 100.0;
const KIB_PER_MIB: f64 = 1024.0;
/// Fields of `/proc/PID/stat`, counted from the state behind the process name.
const USER_TIME: usize = 11;
const SYSTEM_TIME: usize = 12;
const START_TIME: usize = 19;
/// The start scripts write the PID file right after they start the process.
const PID_FILE_DELAY: Duration = Duration::from_secs(5);

pub struct ProcessReading {
    pub pid: u32,
    pub cpu_seconds: f64,
    pub memory_mib: f64,
    /// Seconds since the epoch.
    pub started_at: u64,
}

impl ProcessReading {
    pub fn of(pid: u32) -> Result<Self> {
        let folder = PathBuf::from(format!("/proc/{pid}"));
        let stat = fs::read_to_string(folder.join("stat"))?;
        // The name may contain spaces and brackets.
        let (_, behind_name) = stat
            .rsplit_once(')')
            .ok_or(MonitorError::Unreadable("process"))?;
        let fields: Vec<&str> = behind_name.split_whitespace().collect();
        let seconds = |index: usize| -> Result<f64> {
            fields
                .get(index)
                .and_then(|field| field.parse::<f64>().ok())
                .map(|ticks| ticks / CLOCK_TICKS_PER_SECOND)
                .ok_or(MonitorError::Unreadable("process"))
        };
        let status = fs::read_to_string(folder.join("status"))?;
        // A process that has just ended has no memory left.
        let memory = kib_field(&status, "VmRSS:").ok_or(MonitorError::Unreadable("memory"))?;
        Ok(Self {
            pid,
            cpu_seconds: seconds(USER_TIME)? + seconds(SYSTEM_TIME)?,
            memory_mib: memory / KIB_PER_MIB,
            started_at: boot_time()? + seconds(START_TIME)? as u64,
        })
    }

    /// Returns nothing if the service is not running, even if another process has its old PID.
    pub fn of_service(runtime: &Path, name: &str) -> Option<Self> {
        let file = runtime.join(format!("{name}.pid"));
        let pid = fs::read_to_string(&file).ok()?.trim().parse().ok()?;
        let written = fs::metadata(&file).ok()?.modified().ok()?;
        let reading = Self::of(pid).ok()?;
        (reading.started_at <= epoch_seconds(written + PID_FILE_DELAY)).then_some(reading)
    }
}

pub fn epoch_seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
