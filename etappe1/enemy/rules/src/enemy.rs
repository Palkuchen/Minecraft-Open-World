use crate::area::{Area, Point};

/// All durations are in ticks.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub sight: f64,
    pub reach: f64,
    pub radius: f64,
    pub half_height: f64,
    pub wind_up: i64,
    pub recovery: i64,
    pub path_interval: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Target<Id> {
    pub id: Id,
    pub position: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action<Id> {
    Approach(Point),
    Announce(Area),
    Strike { area: Area, victims: Vec<Id> },
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Hunting { next_path: i64 },
    WindingUp { area: Area, strike_at: i64 },
    Recovering { until: i64 },
}

/// The caller passes the current tick, so a skipped or late call never stretches an attack.
#[derive(Debug)]
pub struct Enemy {
    profile: Profile,
    phase: Phase,
}

impl Enemy {
    pub const fn new(profile: Profile) -> Self {
        Self {
            profile,
            phase: Phase::Hunting { next_path: 0 },
        }
    }

    pub fn update<Id: Clone>(
        &mut self,
        now: i64,
        position: Point,
        targets: &[Target<Id>],
    ) -> Option<Action<Id>> {
        match self.phase {
            Phase::Hunting { next_path } => self.hunt(now, next_path, position, targets),
            Phase::WindingUp { area, strike_at } if now >= strike_at => {
                self.phase = Phase::Recovering {
                    until: now + self.profile.recovery,
                };
                Some(Action::Strike {
                    area,
                    victims: inside(&area, targets),
                })
            }
            Phase::Recovering { until } if now >= until => {
                self.phase = Phase::Hunting { next_path: now };
                None
            }
            Phase::WindingUp { .. } | Phase::Recovering { .. } => None,
        }
    }

    fn hunt<Id: Clone>(
        &mut self,
        now: i64,
        next_path: i64,
        position: Point,
        targets: &[Target<Id>],
    ) -> Option<Action<Id>> {
        let (target, distance) = nearest(position, targets)?;
        if distance > self.profile.sight {
            return None;
        }
        let area = Area {
            center: target,
            radius: self.profile.radius,
            half_height: self.profile.half_height,
        };
        if distance <= self.profile.reach && (target.y - position.y).abs() <= area.half_height {
            self.phase = Phase::WindingUp {
                area,
                strike_at: now + self.profile.wind_up,
            };
            return Some(Action::Announce(area));
        }
        if now < next_path {
            return None;
        }
        self.phase = Phase::Hunting {
            next_path: now + self.profile.path_interval,
        };
        Some(Action::Approach(target))
    }
}

fn nearest<Id>(position: Point, targets: &[Target<Id>]) -> Option<(Point, f64)> {
    targets
        .iter()
        .map(|target| {
            let distance = position.horizontal_distance(target.position);
            (target.position, distance)
        })
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
}

fn inside<Id: Clone>(area: &Area, targets: &[Target<Id>]) -> Vec<Id> {
    targets
        .iter()
        .filter(|target| area.contains(target.position))
        .map(|target| target.id.clone())
        .collect()
}
