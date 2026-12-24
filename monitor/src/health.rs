//! Decides what the page warns about.

use crate::snapshot::{MachineState, ServiceState};

/// A level that needs longer than this falls behind.
const TICK_BUDGET_MS: f64 = 50.0;
/// The limit of the spec for the mean, half of the budget.
const HIGH_MEAN_TICK_MS: f64 = 25.0;
const MIN_FREE_MEMORY_SHARE: f64 = 0.1;
const MIN_FREE_DISK_GIB: f64 = 2.0;
const HIGH_STOLEN_SHARE: f64 = 0.1;

#[must_use]
pub fn problems(machine: &MachineState, services: &[ServiceState]) -> Vec<String> {
    let mut problems: Vec<String> = services.iter().filter_map(problem_of).collect();
    if machine.memory_available_mib < machine.memory_total_mib * MIN_FREE_MEMORY_SHARE {
        problems.push(format!(
            "Nur noch {:.0} MB Arbeitsspeicher frei",
            machine.memory_available_mib
        ));
    }
    if machine.disk_free_gib < MIN_FREE_DISK_GIB {
        problems.push(format!(
            "Nur noch {:.1} GB Speicherplatz frei",
            machine.disk_free_gib
        ));
    }
    if machine.stolen_share > HIGH_STOLEN_SHARE {
        problems.push(format!(
            "Der Anbieter gibt {:.0} % der Rechenzeit an andere",
            machine.stolen_share * 100.0
        ));
    }
    problems
}

fn problem_of(service: &ServiceState) -> Option<String> {
    let label = &service.label;
    if !service.is_running {
        return Some(format!("{label} läuft nicht"));
    }
    if service.answers == Some(false) {
        return Some(format!("{label} antwortet nicht"));
    }
    if service.is_level && service.answers.is_none() && !service.is_starting {
        return Some(format!("{label} meldet keine Tickzeiten"));
    }
    let ticks = service.ticks?;
    if ticks.p95_ms > TICK_BUDGET_MS {
        return Some(format!("{label} ruckelt"));
    }
    (ticks.mean_ms > HIGH_MEAN_TICK_MS).then(|| format!("{label} ist stark ausgelastet"))
}
