use std::time::{Duration, Instant};

use azalea::{
    BlockPos, Vec3, WalkDirection, core::position::ChunkPos, prelude::*,
    protocol::packets::game::ClientboundGamePacket,
};

use crate::{
    figure::Figure,
    geometry::{POSITION_TOLERANCE, Side},
    report::{Crossing, Report},
};

const CROSSING_TIMEOUT: Duration = Duration::from_secs(20);
const SETTLE_TICKS: u32 = 10;
const HOTBAR_SLOTS: usize = 9;
const PITCH: f32 = 12.5;

enum Phase {
    Settling(u32),
    Walking { since: Instant },
    Crossing(Observation),
}

struct Observation {
    entered: Instant,
    entry_x: f64,
    configuration: Option<Instant>,
    login: Option<Instant>,
    chunks: Vec<ChunkPos>,
}

pub struct Course {
    pub report: Report,
    pub is_finished: bool,
    phase: Phase,
    before: Option<Figure>,
    entry_x: Option<f64>,
}

impl Default for Course {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Course {
    pub fn new(crossings: usize) -> Self {
        Self {
            report: Report::new(crossings),
            is_finished: false,
            phase: Phase::Settling(SETTLE_TICKS),
            before: None,
            entry_x: None,
        }
    }

    pub fn fail(&mut self, problem: String) {
        self.report.add_problem(problem);
        self.is_finished = true;
    }

    pub fn observe(&mut self, packet: &ClientboundGamePacket) {
        let Phase::Crossing(observation) = &mut self.phase else {
            return;
        };
        match packet {
            ClientboundGamePacket::StartConfiguration(_) => {
                observation.configuration = Some(Instant::now());
            }
            ClientboundGamePacket::Login(_) => {
                observation.login = Some(Instant::now());
                observation.chunks.clear();
            }
            ClientboundGamePacket::LevelChunkWithLight(chunk) => {
                observation.chunks.push(ChunkPos::new(chunk.x, chunk.z));
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        let position = bot.position()?;
        let target = self.side().other();
        match &mut self.phase {
            Phase::Settling(0) => self.start_walking(bot, position)?,
            Phase::Settling(ticks) => *ticks -= 1,
            Phase::Walking { since } => {
                let since = *since;
                if self.side().is_in_gate(position) {
                    bot.walk(WalkDirection::None);
                    self.entry_x = Some(position.x);
                    self.phase = Phase::Crossing(Observation {
                        entered: Instant::now(),
                        entry_x: position.x,
                        configuration: None,
                        login: None,
                        chunks: Vec::new(),
                    });
                } else if since.elapsed() > CROSSING_TIMEOUT {
                    self.fail(format!("never reached the gate, stuck at {position:?}"));
                }
            }
            Phase::Crossing(observation) => {
                if let Some(crossing) = finished(observation, position, target) {
                    self.report.add_crossing(crossing);
                    self.phase = Phase::Settling(SETTLE_TICKS);
                } else if observation.entered.elapsed() > CROSSING_TIMEOUT {
                    let problem = format!("crossing did not finish, stuck at {position:?}");
                    self.fail(problem);
                }
            }
        }
        Ok(())
    }

    const fn side(&self) -> Side {
        Side::after(self.report.count())
    }

    fn start_walking(&mut self, bot: &Client, position: Vec3) -> eyre::Result<()> {
        self.check_state(bot, position)?;
        if self.report.is_complete() {
            self.is_finished = true;
            return Ok(());
        }
        let slot = (self.report.count() % HOTBAR_SLOTS) as u8;
        bot.set_selected_hotbar_slot(slot);
        bot.set_direction(self.side().yaw_to_gate(), PITCH)?;
        bot.walk(WalkDirection::Forward);
        self.phase = Phase::Walking {
            since: Instant::now(),
        };
        Ok(())
    }

    fn check_state(&mut self, bot: &Client, position: Vec3) -> eyre::Result<()> {
        let now = Figure::of(bot)?;
        match &self.before {
            None if !now.is_equipped() => self
                .report
                .add_problem("the new figure has no test kit".to_owned()),
            None => {}
            Some(before) => {
                let expected_slot = ((self.report.count() - 1) % HOTBAR_SLOTS) as u8;
                for difference in before.with_slot(expected_slot).differences(&now) {
                    self.report.add_problem(difference);
                }
                self.check_view(bot)?;
            }
        }
        if let Some(entry_x) = self.entry_x
            && (position.x - entry_x).abs() > POSITION_TOLERANCE
        {
            self.report
                .add_problem(format!("x moved from {entry_x} to {}", position.x));
        }
        self.before = Some(now);
        Ok(())
    }

    fn check_view(&mut self, bot: &Client) -> eyre::Result<()> {
        let direction = bot.direction()?;
        let expected = self.side().other().yaw_to_gate();
        let turn = (direction.y_rot() - expected).rem_euclid(360.0);
        if turn.min(360.0 - turn) > 1.0 || (direction.x_rot() - PITCH).abs() > 1.0 {
            self.report
                .add_problem(format!("view changed to {direction:?}"));
        }
        Ok(())
    }
}

fn finished(observation: &Observation, position: Vec3, target: Side) -> Option<Crossing> {
    let (configuration, login) = (observation.configuration?, observation.login?);
    let has_arrived = target.is_at_arrival(position)
        && (position.x - observation.entry_x).abs() < POSITION_TOLERANCE;
    let has_ground = observation
        .chunks
        .contains(&ChunkPos::from(BlockPos::from(position)));
    (has_arrived && has_ground).then(|| Crossing {
        configuration: configuration - observation.entered,
        login: login - observation.entered,
        playable: observation.entered.elapsed(),
    })
}
