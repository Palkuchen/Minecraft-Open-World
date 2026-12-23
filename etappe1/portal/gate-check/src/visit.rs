//! Joins, checks that the figure still owns exactly the untouched test kit, and stays for a while.

use azalea::prelude::*;

use crate::figure::Figure;

const SETTLE_TICKS: u32 = 20;

pub struct Visit {
    pub problems: usize,
    pub is_finished: bool,
    ticks: u32,
    stay_ticks: u32,
}

impl Visit {
    #[must_use]
    pub const fn new(stay_ticks: u32) -> Self {
        Self {
            problems: 0,
            is_finished: false,
            ticks: 0,
            stay_ticks,
        }
    }

    pub fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        self.ticks += 1;
        if self.ticks == SETTLE_TICKS {
            println!("joined at {:?}", bot.position()?);
            if let Some(problem) = Figure::of(bot)?.kit_problem() {
                self.report(problem);
            }
        }
        self.is_finished = self.ticks >= SETTLE_TICKS + self.stay_ticks;
        Ok(())
    }

    pub fn report(&mut self, problem: String) {
        println!("problem: {problem}");
        self.problems += 1;
    }
}
