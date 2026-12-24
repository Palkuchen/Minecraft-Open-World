use azalea::{
    Vec3,
    ecs::prelude::With,
    entity::{Position, metadata::BlockDisplay},
};
use eyre::Result;

use super::TestBot;

const PARTS: usize = 16;

/** The marked area as a client sees it: a circle of block displays on the floor. */
#[derive(Clone, Copy, Debug)]
pub struct Warning {
    pub center: Vec3,
    pub radius: f64,
}

impl Warning {
    /** Returns nothing until the whole circle has arrived. */
    pub fn seen_by(bot: &TestBot) -> Result<Option<Self>> {
        let parts = part_positions(bot)?;
        if parts.len() < PARTS {
            return Ok(None);
        }
        let sum = parts.iter().fold(Vec3::ZERO, |sum, part| sum + *part);
        let center = sum * (1.0 / parts.len() as f64);
        Ok(Some(Self {
            center,
            radius: horizontal_distance(center, parts[0]),
        }))
    }

    pub fn is_gone(bot: &TestBot) -> Result<bool> {
        Ok(part_positions(bot)?.is_empty())
    }

    pub fn contains(&self, position: Vec3) -> bool {
        horizontal_distance(self.center, position) <= self.radius
    }

    /** A point outside the area, straight away from its center. */
    pub fn escape_from(&self, position: Vec3, margin: f64) -> Vec3 {
        let away = Vec3::new(position.x - self.center.x, 0.0, position.z - self.center.z);
        let length = away.x.hypot(away.z);
        let direction = if length > f64::EPSILON {
            away * (1.0 / length)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let mut target = self.center + direction * (self.radius + margin);
        target.y = position.y;
        target
    }
}

fn part_positions(bot: &TestBot) -> Result<Vec<Vec3>> {
    let parts = bot
        .client
        .nearest_entities_by::<&Position, With<BlockDisplay>>(|_: &Position| true)?;
    parts.iter().map(|part| Ok(part.position()?)).collect()
}

fn horizontal_distance(left: Vec3, right: Vec3) -> f64 {
    (left.x - right.x).hypot(left.z - right.z)
}
