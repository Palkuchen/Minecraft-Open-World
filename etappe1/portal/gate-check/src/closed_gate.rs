//! Enters the gate while the target level is down. The figure must come back unchanged and free.

use azalea::{WalkDirection, prelude::*};

use crate::{figure::Figure, geometry::Side};

const SETTLE_TICKS: u32 = 20;
const TIMEOUT_TICKS: u32 = 400;

enum Phase {
    Settling,
    Walking,
    Waiting,
    WalkingAgain,
}

pub struct ClosedGate {
    pub problems: usize,
    pub is_finished: bool,
    phase: Phase,
    ticks: u32,
    before: Option<Figure>,
}

impl Default for ClosedGate {
    fn default() -> Self {
        Self {
            problems: 0,
            is_finished: false,
            phase: Phase::Settling,
            ticks: 0,
            before: None,
        }
    }
}

impl ClosedGate {
    pub fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        self.ticks += 1;
        let position = bot.position()?;
        match self.phase {
            Phase::Settling if self.ticks >= SETTLE_TICKS => {
                self.before = Some(Figure::of(bot)?);
                self.walk_to_gate(bot, Phase::Walking)?;
            }
            Phase::Walking if Side::A.is_in_gate(position) => {
                bot.walk(WalkDirection::None);
                self.enter(Phase::Waiting);
            }
            Phase::Waiting if Side::A.is_at_arrival(position) => {
                println!("figure came back after {} ticks", self.ticks);
                self.walk_to_gate(bot, Phase::WalkingAgain)?;
            }
            Phase::WalkingAgain if Side::A.is_in_gate(position) => {
                self.compare(&Figure::of(bot)?);
                self.is_finished = true;
            }
            _ if self.ticks > TIMEOUT_TICKS => {
                self.report(format!("stuck at {position:?}"));
                self.is_finished = true;
            }
            _ => {}
        }
        Ok(())
    }

    pub fn report(&mut self, problem: String) {
        println!("problem: {problem}");
        self.problems += 1;
    }

    fn walk_to_gate(&mut self, bot: &Client, next: Phase) -> eyre::Result<()> {
        bot.set_direction(Side::A.yaw_to_gate(), 0.0)?;
        bot.walk(WalkDirection::Forward);
        self.enter(next);
        Ok(())
    }

    const fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.ticks = 0;
    }

    fn compare(&mut self, now: &Figure) {
        let differences = self
            .before
            .as_ref()
            .map(|before| before.differences(now))
            .unwrap_or_default();
        for difference in differences {
            self.report(difference);
        }
    }
}
