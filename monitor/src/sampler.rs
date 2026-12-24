use std::{
    collections::HashMap,
    path::PathBuf,
    process,
    thread::available_parallelism,
    time::{Instant, SystemTime},
};

use crate::{
    config::{Config, Kind, ServiceConfig},
    deaths::FigureBook,
    error::Result,
    health,
    level_report::LevelReport,
    machine::{CpuTimes, Memory, free_disk_gib},
    ping,
    process::{ProcessReading, epoch_seconds},
    snapshot::{MachineState, ServiceState, Snapshot},
};

const OWN_NAME: &str = "monitor";
const OWN_LABEL: &str = "Überwachung";
/// Three missed reports of a level that ticks normally.
const MAX_REPORT_AGE_SECONDS: u64 = 15;

/// Takes one snapshot after the other and remembers what it needs to compute shares.
pub struct Sampler {
    config: Config,
    runtime: PathBuf,
    machine_cpu: CpuTimes,
    service_cpu: HashMap<u32, f64>,
    sampled_at: Instant,
    started: Instant,
}

impl Sampler {
    pub fn new(config: Config, runtime: PathBuf) -> Result<Self> {
        Ok(Self {
            config,
            runtime,
            machine_cpu: CpuTimes::read()?,
            service_cpu: HashMap::new(),
            sampled_at: Instant::now(),
            started: Instant::now(),
        })
    }

    pub fn sample(&mut self) -> Result<Snapshot> {
        let elapsed = self.sampled_at.elapsed().as_secs_f64();
        self.sampled_at = Instant::now();
        let machine = self.machine()?;
        let before = std::mem::take(&mut self.service_cpu);
        let mut players = None;
        let mut services = Vec::with_capacity(self.config.services.len() + 1);
        for service in &self.config.services {
            let reading = ProcessReading::of_service(&self.runtime, &service.name);
            let mut state = ServiceState {
                name: service.name.clone(),
                label: service.label.clone(),
                is_level: service.kind == Kind::Level,
                ..ServiceState::default()
            };
            if let Some(reading) = reading {
                describe(&mut state, &reading, &before, elapsed);
                self.service_cpu.insert(reading.pid, reading.cpu_seconds);
                self.question(service, &mut state, &mut players);
            }
            services.push(state);
        }
        let problems = health::problems(&machine, &services);
        let own = ProcessReading::of(process::id())?;
        let mut state = ServiceState {
            name: OWN_NAME.to_owned(),
            label: OWN_LABEL.to_owned(),
            ..ServiceState::default()
        };
        describe(&mut state, &own, &before, elapsed);
        self.service_cpu.insert(own.pid, own.cpu_seconds);
        services.push(state);
        Ok(Snapshot {
            at: epoch_seconds(SystemTime::now()),
            sample_seconds: self.config.sample_seconds,
            machine,
            players,
            services,
            figures: FigureBook::read(&self.runtime.join(&self.config.database)).ok(),
            own_cpu_cores: own.cpu_seconds / self.started.elapsed().as_secs_f64().max(1.0),
            problems,
        })
    }

    fn machine(&mut self) -> Result<MachineState> {
        let cpu = CpuTimes::read()?;
        let share = cpu.share_since(self.machine_cpu);
        self.machine_cpu = cpu;
        let memory = Memory::read()?;
        Ok(MachineState {
            cores: available_parallelism()?.get(),
            cpu_share: share.busy,
            stolen_share: share.stolen,
            memory_total_mib: memory.total_mib,
            memory_available_mib: memory.available_mib,
            disk_free_gib: free_disk_gib(&self.runtime)?,
        })
    }

    fn question(
        &self,
        service: &ServiceConfig,
        state: &mut ServiceState,
        players: &mut Option<u32>,
    ) {
        match (service.kind, service.address) {
            (Kind::Proxy, Some(address)) => {
                let answer = ping::ask_proxy(address).ok();
                state.answers = Some(answer.is_some());
                state.answer_ms = answer.as_ref().map(|answer| answer.millis);
                *players = answer.map(|answer| answer.players);
            }
            (Kind::Helper, Some(address)) => {
                state.answers = Some(ping::accepts_connections(address));
            }
            (Kind::Level, _) => self.read_report(state),
            (_, None) => {}
        }
    }

    fn read_report(&self, state: &mut ServiceState) {
        let now = epoch_seconds(SystemTime::now());
        state.is_starting = state
            .started_at
            .is_some_and(|started| now.saturating_sub(started) <= MAX_REPORT_AGE_SECONDS);
        let Ok((report, written)) = LevelReport::read(&self.runtime, &state.name) else {
            return;
        };
        let written = epoch_seconds(written);
        // The report of the previous run says nothing about this one.
        if state.started_at.is_some_and(|started| written < started) {
            return;
        }
        let age = now.saturating_sub(written);
        let is_fresh = age <= MAX_REPORT_AGE_SECONDS;
        state.answers = Some(is_fresh);
        if is_fresh {
            state.ticks = report.ticks();
            state.players = report.players;
        }
    }
}

/// The CPU share needs two readings, so the first snapshot of a process has none.
fn describe(
    state: &mut ServiceState,
    reading: &ProcessReading,
    before: &HashMap<u32, f64>,
    elapsed: f64,
) {
    state.is_running = true;
    state.started_at = Some(reading.started_at);
    state.memory_mib = Some(reading.memory_mib);
    state.cpu_cores = before
        .get(&reading.pid)
        .map(|before| ((reading.cpu_seconds - before) / elapsed).max(0.0));
}
