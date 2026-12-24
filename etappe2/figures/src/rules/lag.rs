//! Decides whether the server was running badly enough to take back a death.

use std::{collections::VecDeque, time::Duration};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LagRules {
    pub window: Duration,
    pub max_mean_tick: Duration,
    /// A single freeze this long counts too, even if the server catches up quickly afterwards.
    pub max_single_tick: Duration,
}

impl Default for LagRules {
    fn default() -> Self {
        Self {
            window: Duration::from_secs(5),
            max_mean_tick: Duration::from_millis(100),
            max_single_tick: Duration::from_secs(1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TickReport {
    pub mean_ms: f32,
    pub longest_ms: f32,
    pub lagging: bool,
}

/// Measures from the start of one tick to the start of the next, so pauses between ticks count.
pub struct TickWatch {
    rules: LagRules,
    starts: VecDeque<Duration>,
}

impl TickWatch {
    #[must_use]
    pub const fn new(rules: LagRules) -> Self {
        Self {
            rules,
            starts: VecDeque::new(),
        }
    }

    pub fn tick_started(&mut self, now: Duration) {
        self.starts.push_back(now);
        let horizon = now.saturating_sub(self.rules.window);
        // The tick that was running when the window began still belongs to it.
        while self.starts.get(1).is_some_and(|next| *next <= horizon) {
            self.starts.pop_front();
        }
    }

    #[must_use]
    pub fn report(&self, now: Duration) -> TickReport {
        let horizon = now.saturating_sub(self.rules.window);
        let ends = self.starts.iter().skip(1).copied().chain([now]);
        let ticks: Vec<Duration> = self
            .starts
            .iter()
            .zip(ends)
            .filter(|(_, end)| *end > horizon)
            .map(|(start, end)| end.saturating_sub(*start))
            .collect();
        let longest = ticks.iter().copied().max().unwrap_or_default();
        // The tick that is still running would pull the mean down, unless it is already long.
        let finished = ticks.len().saturating_sub(1);
        let mean = if finished == 0 {
            longest
        } else {
            ticks[..finished].iter().sum::<Duration>() / u32::try_from(finished).unwrap_or(u32::MAX)
        };
        TickReport {
            mean_ms: millis(mean),
            longest_ms: millis(longest),
            lagging: mean > self.rules.max_mean_tick || longest >= self.rules.max_single_tick,
        }
    }
}

fn millis(duration: Duration) -> f32 {
    duration.as_secs_f32() * 1000.0
}
