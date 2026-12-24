use std::{fmt, fs, path::Path};

use eyre::Result;
use serde::Serialize;

const REPORT_FILE: &str = "report.json";

#[derive(Serialize)]
struct Check {
    name: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
pub struct Report {
    scenario: String,
    checks: Vec<Check>,
    measurements: Vec<(String, String)>,
}

impl Report {
    pub fn new(scenario: &str) -> Self {
        Self {
            scenario: scenario.to_owned(),
            checks: Vec::new(),
            measurements: Vec::new(),
        }
    }

    pub fn check(&mut self, name: &str, passed: bool, detail: impl Into<String>) {
        let detail = detail.into();
        println!("[{}] {name}: {detail}", if passed { "ok" } else { "FAIL" });
        self.checks.push(Check {
            name: name.to_owned(),
            passed,
            detail,
        });
    }

    pub fn measure(&mut self, name: &str, value: impl Into<String>) {
        self.measurements.push((name.to_owned(), value.into()));
    }

    pub fn passed(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|check| check.passed)
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir)?;
        fs::write(dir.join(REPORT_FILE), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "\n== {} ==", self.scenario)?;
        for check in &self.checks {
            let mark = if check.passed { "PASS" } else { "FAIL" };
            writeln!(f, "{mark}  {}: {}", check.name, check.detail)?;
        }
        for (name, value) in &self.measurements {
            writeln!(f, "      {name}: {value}")?;
        }
        write!(f, "=> {}", if self.passed() { "PASS" } else { "FAIL" })
    }
}
