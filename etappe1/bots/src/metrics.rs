use std::{fs, time::Instant};

use eyre::{Result, eyre};

const CLOCK_TICKS_PER_SECOND: f64 = 100.0;
const KIB_PER_MIB: f64 = 1024.0;
const STAT_UTIME_FIELD: usize = 11;
const STAT_STIME_FIELD: usize = 12;

pub struct ProcessSampler {
    pid: u32,
    started: Instant,
    cpu_at_start: f64,
}

pub struct ProcessSample {
    pub resident_mib: f64,
    pub cpu_cores: f64,
}

impl ProcessSampler {
    pub fn start(pid: u32) -> Result<Self> {
        Ok(Self {
            pid,
            started: Instant::now(),
            cpu_at_start: cpu_seconds(pid)?,
        })
    }

    /** CPU usage is averaged over the time since the sampler was started. */
    pub fn sample(&self) -> Result<ProcessSample> {
        let used = cpu_seconds(self.pid)? - self.cpu_at_start;
        Ok(ProcessSample {
            resident_mib: resident_mib(self.pid)?,
            cpu_cores: used / self.started.elapsed().as_secs_f64(),
        })
    }
}

fn cpu_seconds(pid: u32) -> Result<f64> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat"))?;
    let (_, after_name) = stat
        .rsplit_once(')')
        .ok_or_else(|| eyre!("unexpected format of /proc/{pid}/stat"))?;
    let fields: Vec<&str> = after_name.split_whitespace().collect();
    let ticks =
        fields[STAT_UTIME_FIELD].parse::<f64>()? + fields[STAT_STIME_FIELD].parse::<f64>()?;
    Ok(ticks / CLOCK_TICKS_PER_SECOND)
}

fn resident_mib(pid: u32) -> Result<f64> {
    let status = fs::read_to_string(format!("/proc/{pid}/status"))?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .ok_or_else(|| eyre!("process {pid} has no resident memory"))?;
    let kib: f64 = line.trim().trim_end_matches("kB").trim().parse()?;
    Ok(kib / KIB_PER_MIB)
}
