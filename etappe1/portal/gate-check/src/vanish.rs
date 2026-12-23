//! Cuts the connection around the moment of crossing, as a lost network would.

use azalea::{WalkDirection, prelude::*};

use crate::geometry::Side;

const SETTLE_TICKS: u32 = 20;
const TIMEOUT_TICKS: u32 = 400;

pub struct Vanish {
    pub problems: usize,
    pub is_finished: bool,
    ticks: u32,
    ticks_in_gate: u32,
    vanish_after: u32,
}

impl Vanish {
    #[must_use]
    pub const fn new(vanish_after: u32) -> Self {
        Self {
            problems: 0,
            is_finished: false,
            ticks: 0,
            ticks_in_gate: 0,
            vanish_after,
        }
    }

    pub fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        self.ticks += 1;
        if self.ticks == SETTLE_TICKS {
            bot.set_direction(Side::A.yaw_to_gate(), 0.0)?;
            bot.walk(WalkDirection::Forward);
        }
        if self.ticks_in_gate > 0 || Side::A.is_in_gate(bot.position()?) {
            self.ticks_in_gate += 1;
        }
        if self.ticks_in_gate > self.vanish_after {
            self.is_finished = true;
        } else if self.ticks > TIMEOUT_TICKS {
            self.report("never reached the gate".to_owned());
            self.is_finished = true;
        }
        Ok(())
    }

    pub fn report(&mut self, problem: String) {
        println!("problem: {problem}");
        self.problems += 1;
    }
}
