use std::time::Duration;

const REQUIRED: Duration = Duration::from_secs(3);

/// Times since the figure stepped into the gate.
#[derive(Debug, Clone, Copy)]
pub struct Crossing {
    pub configuration: Duration,
    pub login: Duration,
    pub playable: Duration,
}

pub struct Report {
    planned: usize,
    crossings: Vec<Crossing>,
    problems: Vec<String>,
}

impl Report {
    pub const fn new(planned: usize) -> Self {
        Self {
            planned,
            crossings: Vec::new(),
            problems: Vec::new(),
        }
    }

    pub fn add_crossing(&mut self, crossing: Crossing) {
        self.crossings.push(crossing);
    }

    pub fn add_problem(&mut self, problem: String) {
        println!("crossing {}: {problem}", self.crossings.len());
        self.problems.push(problem);
    }

    pub fn is_complete(&self) -> bool {
        self.crossings.len() >= self.planned
    }

    pub const fn count(&self) -> usize {
        self.crossings.len()
    }

    pub fn print(&self) -> bool {
        println!("crossings: {} of {}", self.crossings.len(), self.planned);
        self.print_times("gate to configuration", |crossing| crossing.configuration);
        self.print_times("gate to login", |crossing| crossing.login);
        self.print_times("gate to playable", |crossing| crossing.playable);
        self.print_times("client in loading state", |crossing| {
            crossing.playable - crossing.configuration
        });
        println!("problems: {}", self.problems.len());
        let is_fast = self.crossings.iter().all(|c| c.playable <= REQUIRED);
        let passed = self.is_complete() && self.problems.is_empty() && is_fast;
        println!("result: {}", if passed { "passed" } else { "FAILED" });
        passed
    }

    fn print_times(&self, name: &str, time: impl Fn(&Crossing) -> Duration) {
        let mut times: Vec<Duration> = self.crossings.iter().map(time).collect();
        times.sort();
        if let (Some(min), Some(max)) = (times.first(), times.last()) {
            let median = times[times.len() / 2];
            println!(
                "{name}: min {} ms, median {} ms, max {} ms",
                min.as_millis(),
                median.as_millis(),
                max.as_millis()
            );
        }
    }
}
