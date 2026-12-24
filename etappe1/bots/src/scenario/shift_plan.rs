use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelSide {
    A,
    B,
}

/** Decides when a bot changes levels. Bots swap in pairs, so both levels stay equally full. */
pub struct ShiftPlan {
    starts_in_b: bool,
    period: Duration,
    offset: Duration,
}

impl ShiftPlan {
    pub fn new(index: usize, bots: usize, period: Duration) -> Self {
        let pairs = (bots / 2).max(1);
        Self {
            starts_in_b: index >= pairs,
            period,
            offset: period.mul_f64(((index % pairs) + 1) as f64 / pairs as f64),
        }
    }

    pub fn side_at(&self, elapsed: Duration) -> LevelSide {
        let swaps = self.swaps_until(elapsed);
        if self.starts_in_b == (swaps % 2 == 0) {
            LevelSide::B
        } else {
            LevelSide::A
        }
    }

    pub fn next_swap(&self, elapsed: Duration) -> Duration {
        self.offset + self.period * self.swaps_until(elapsed)
    }

    fn swaps_until(&self, elapsed: Duration) -> u32 {
        elapsed.checked_sub(self.offset).map_or(0, |since| {
            (since.as_secs() / self.period.as_secs()) as u32 + 1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTS: usize = 20;
    const PERIOD: Duration = Duration::from_secs(300);

    #[test]
    fn levels_stay_balanced() {
        let plans: Vec<_> = (0..BOTS)
            .map(|index| ShiftPlan::new(index, BOTS, PERIOD))
            .collect();
        for second in 0..PERIOD.as_secs() * 3 {
            let elapsed = Duration::from_secs(second);
            let in_a = plans
                .iter()
                .filter(|plan| plan.side_at(elapsed) == LevelSide::A)
                .count();
            assert_eq!(in_a, BOTS / 2);
        }
    }

    #[test]
    fn side_changes_exactly_at_the_next_swap() {
        let plan = ShiftPlan::new(3, BOTS, PERIOD);
        let swap = plan.next_swap(Duration::ZERO);
        let before = swap - Duration::from_millis(1);
        assert_ne!(plan.side_at(before), plan.side_at(swap));
        assert_eq!(plan.next_swap(swap), swap + PERIOD);
    }
}
