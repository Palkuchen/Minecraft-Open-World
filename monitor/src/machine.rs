//! Reads the state of the whole computer.

use std::{fs, path::Path};

use crate::error::{MonitorError, Result};

const KIB_PER_MIB: f64 = 1024.0;
const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const IDLE_FIELD: usize = 3;
const WAIT_FIELD: usize = 4;
const STEAL_FIELD: usize = 7;
/// The fields behind these are already part of the first ones.
const CPU_FIELDS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub total_mib: f64,
    pub available_mib: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CpuTimes {
    pub total: f64,
    pub idle: f64,
    /// Time in which the host gave this virtual computer nothing.
    pub stolen: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CpuShare {
    pub busy: f64,
    pub stolen: f64,
}

impl Memory {
    pub fn read() -> Result<Self> {
        let text = fs::read_to_string("/proc/meminfo")?;
        let mib = |name| {
            kib_field(&text, name)
                .map(|kib| kib / KIB_PER_MIB)
                .ok_or(MonitorError::Unreadable("memory"))
        };
        Ok(Self {
            total_mib: mib("MemTotal:")?,
            available_mib: mib("MemAvailable:")?,
        })
    }
}

impl CpuTimes {
    pub fn read() -> Result<Self> {
        Self::parse(&fs::read_to_string("/proc/stat")?).ok_or(MonitorError::Unreadable("CPU"))
    }

    pub fn parse(text: &str) -> Option<Self> {
        let fields: Vec<f64> = text
            .lines()
            .next()?
            .split_whitespace()
            .skip(1)
            .take(CPU_FIELDS)
            .map_while(|field| field.parse().ok())
            .collect();
        Some(Self {
            total: fields.iter().sum(),
            idle: fields.get(IDLE_FIELD)? + fields.get(WAIT_FIELD)?,
            stolen: *fields.get(STEAL_FIELD)?,
        })
    }

    /// Shares of all cores together, from 0 to 1.
    #[must_use]
    pub fn share_since(self, before: Self) -> CpuShare {
        let total = (self.total - before.total).max(1.0);
        let stolen = self.stolen - before.stolen;
        let idle = self.idle - before.idle;
        CpuShare {
            busy: ((total - idle - stolen) / total).clamp(0.0, 1.0),
            stolen: (stolen / total).clamp(0.0, 1.0),
        }
    }
}

pub fn free_disk_gib(path: &Path) -> Result<f64> {
    let disk = rustix::fs::statvfs(path).map_err(std::io::Error::from)?;
    Ok(disk.f_bavail as f64 * disk.f_frsize as f64 / BYTES_PER_GIB)
}

pub fn boot_time() -> Result<u64> {
    fs::read_to_string("/proc/stat")?
        .lines()
        .find_map(|line| line.strip_prefix("btime "))
        .and_then(|value| value.trim().parse().ok())
        .ok_or(MonitorError::Unreadable("boot time"))
}

pub fn kib_field(text: &str, name: &str) -> Option<f64> {
    let line = text.lines().find_map(|line| line.strip_prefix(name))?;
    line.split_whitespace().next()?.parse().ok()
}
