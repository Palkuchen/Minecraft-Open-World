use serde::Deserialize;
use thiserror::Error;

use crate::{Tick, geometry::Shape};

/// 800 ms as the specification asks for, plus 100 ms for the way to the player and back.
pub const SHORTEST_WIND_UP: Tick = 18;
const FULL_HEALTH: f64 = 1.0;

/// One enemy or boss, read from a file in `etappe3/enemies`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Description {
    /// Shown to players.
    pub name: String,
    /// Minecraft mob that lends its looks. The rules do not use it.
    pub body: String,
    pub health: f64,
    pub speed: f64,
    pub sight: f64,
    /// The enemy never follows anybody further than this from where it started.
    pub leash: f64,
    pub group: Option<GroupScaling>,
    pub phases: Vec<Phase>,
}

/// Bosses only: health for a group of `players`, more for every further player.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupScaling {
    pub players: usize,
    pub health_per_extra_player: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// The phase starts at this share of the full health and never ends early.
    pub from_health: f64,
    /// Used in this order, skipping attacks that are out of range.
    pub attacks: Vec<Attack>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub name: String,
    pub shape: Shape,
    pub aim: Aim,
    pub nearest: f64,
    pub furthest: f64,
    pub wind_up: Tick,
    pub recovery: Tick,
    pub damage: f32,
    /// Push away from the enemy, in blocks per tick.
    pub knockback: f64,
    /// How far the enemy itself moves ahead with the strike.
    #[serde(default)]
    pub lunge: f64,
    #[serde(default)]
    pub marks: Marks,
    pub warning_sound: String,
    pub strike_sound: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    /// The area starts at the enemy and points to its target.
    FromEnemy,
    /// The area lies around the target.
    AtTarget,
}

/// How many players an attack marks at once.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marks {
    /// One further mark for every so many players beyond the first. Zero means never.
    pub players_per_extra_mark: usize,
}

impl Marks {
    pub const fn count(self, players: usize) -> usize {
        match players
            .saturating_sub(1)
            .checked_div(self.players_per_extra_mark)
        {
            Some(extra) => 1 + extra,
            None => 1,
        }
    }
}

#[derive(Debug, Error)]
pub enum DescriptionError {
    #[error("not a valid description: {0}")]
    Syntax(#[from] toml::de::Error),
    #[error("health, speed, sight and leash must be positive")]
    Body,
    #[error("the group needs at least one player and no negative health")]
    Group,
    #[error("phases must start with 1.0 and then go down")]
    PhaseOrder,
    #[error("phase {0} has no attacks")]
    NoAttacks(usize),
    #[error("{attack}: {problem}")]
    Attack {
        attack: String,
        problem: &'static str,
    },
}

impl Description {
    pub fn parse(text: &str) -> Result<Self, DescriptionError> {
        let description: Self = toml::from_str(text)?;
        description.check()?;
        Ok(description)
    }

    fn check(&self) -> Result<(), DescriptionError> {
        let body = [self.health, self.speed, self.sight, self.leash];
        if body.iter().any(|value| *value <= 0.0) {
            return Err(DescriptionError::Body);
        }
        if self
            .group
            .is_some_and(|group| group.players == 0 || group.health_per_extra_player < 0.0)
        {
            return Err(DescriptionError::Group);
        }
        let starts: Vec<f64> = self.phases.iter().map(|phase| phase.from_health).collect();
        let goes_down = starts.windows(2).all(|pair| pair[1] < pair[0]);
        if starts.first() != Some(&FULL_HEALTH) || !goes_down {
            return Err(DescriptionError::PhaseOrder);
        }
        for (index, phase) in self.phases.iter().enumerate() {
            if phase.attacks.is_empty() {
                return Err(DescriptionError::NoAttacks(index));
            }
            phase.attacks.iter().try_for_each(Attack::check)?;
        }
        Ok(())
    }
}

impl Attack {
    fn check(&self) -> Result<(), DescriptionError> {
        let problem = if self.wind_up < SHORTEST_WIND_UP {
            "the warning is too short to dodge"
        } else if !self.shape.is_valid() {
            "the shape is empty or too wide"
        } else if !(0.0..self.furthest).contains(&self.nearest) {
            "the range is empty"
        } else if self.aim == Aim::AtTarget && !matches!(self.shape, Shape::Circle { .. }) {
            "only circles can lie around a target"
        } else if self.recovery <= 0 || self.damage < 0.0 || self.lunge < 0.0 {
            "recovery, damage or lunge is out of bounds"
        } else {
            return Ok(());
        };
        Err(DescriptionError::Attack {
            attack: self.name.clone(),
            problem,
        })
    }
}
