use std::sync::Arc;

use super::{Aim, Attack, Description, Phase, Prowl, Senses, Target};
use crate::{
    Tick,
    geometry::{Area, Direction, Point},
};

const PATH_INTERVAL: Tick = 10;
/// A strike only hits who is still inside this much later. Whoever left in the last moment on
/// their own screen is not hit because of the ping.
const LEAVING_TOLERANCE: Tick = 2;
/// Short enough that it follows a moving target, long enough to look like steps.
const PROWL_INTERVAL: Tick = 6;
/// How far around the target the next step leads, in radians.
const PROWL_ANGLE: f64 = 0.9;
/// A new phase begins with a pause, so nobody has to dodge while reading about it.
const PHASE_PAUSE: Tick = 30;
const HOME_RADIUS: f64 = 1.5;
const MAX_HEIGHT_DIFFERENCE: f64 = 2.0;

#[derive(Clone, Debug)]
pub enum Action<Id> {
    Approach(Point),
    /// Circle around a target without attacking, eyes on it.
    Prowl {
        goal: Point,
        watched: Point,
        pace: f64,
    },
    /// Everybody is gone. The fight starts over with full health.
    GiveUp,
    /// A boss reached the phase with this index.
    ChangePhase(usize),
    /// Mark the areas now. The strike follows at the given tick.
    Announce {
        attack: Attack,
        areas: Vec<Area>,
        strike_at: Tick,
    },
    /// Show the strike and remove the marks.
    Strike {
        attack: Attack,
        areas: Vec<Area>,
    },
    /// The attack reaches these targets.
    Hit {
        attack: Attack,
        victims: Vec<Id>,
    },
}

#[derive(Clone, Debug)]
struct Swing<Id> {
    attack: Attack,
    areas: Vec<Area>,
    strike_at: Tick,
    /// Who was inside at the strike. Empty before.
    caught: Option<Vec<Id>>,
}

#[derive(Clone, Debug)]
enum State<Id> {
    Hunting,
    Swinging(Box<Swing<Id>>),
    Recovering { since: Tick, until: Tick },
}

/// The caller passes the current tick, so a late call never shortens a warning.
#[derive(Debug)]
pub struct Enemy<Id> {
    description: Arc<Description>,
    home: Option<Point>,
    state: State<Id>,
    phase: usize,
    next_attack: usize,
    next_path: Tick,
    /// Changes after every attack, so the circling is not one-sided.
    circles_left: bool,
    engaged: bool,
}

impl<Id: Clone + PartialEq> Enemy<Id> {
    pub const fn new(description: Arc<Description>) -> Self {
        Self {
            description,
            home: None,
            state: State::Hunting,
            phase: 0,
            next_attack: 0,
            next_path: 0,
            circles_left: false,
            engaged: false,
        }
    }

    pub fn description(&self) -> &Description {
        &self.description
    }

    pub fn is_a(&self, description: &Arc<Description>) -> bool {
        Arc::ptr_eq(&self.description, description)
    }

    /// Index of the current phase.
    pub const fn phase(&self) -> usize {
        self.phase
    }

    /// Whether somebody is or was in reach since the last time it gave up.
    pub const fn is_engaged(&self) -> bool {
        self.engaged
    }

    /// Share of a push that moves the enemy. It never leaves its place during a warning, because
    /// the marks stay there.
    pub fn push_share(&self) -> f64 {
        match self.state {
            State::Swinging(_) => 0.0,
            State::Hunting | State::Recovering { .. } => 1.0 - self.description.firmness,
        }
    }

    pub fn update(&mut self, now: Tick, senses: &Senses<'_, Id>) -> Option<Action<Id>> {
        let home = *self.home.get_or_insert(senses.position);
        match &mut self.state {
            State::Hunting => self.hunt(now, home, senses),
            State::Swinging(swing) => {
                let (action, ends) = swing.advance(now, senses.targets);
                if ends {
                    let until = now + swing.attack.recovery;
                    self.state = State::Recovering { since: now, until };
                    self.circles_left = !self.circles_left;
                }
                action
            }
            State::Recovering { until, .. } if now >= *until => {
                self.state = State::Hunting;
                self.next_path = now;
                None
            }
            State::Recovering { since, .. } => {
                let since = *since;
                self.prowl(now, since, home, senses)
            }
        }
    }

    fn hunt(&mut self, now: Tick, home: Point, senses: &Senses<'_, Id>) -> Option<Action<Id>> {
        let (sight, leash) = (self.description.sight, self.description.leash);
        let reachable = senses.reachable(home, sight, leash);
        if reachable.is_empty() {
            return self.go_home(now, home, senses);
        }
        self.engaged = true;
        if let Some(phase) = self.due_phase(senses.health) {
            self.phase = phase;
            self.next_attack = 0;
            self.state = State::Recovering {
                since: now,
                until: now + PHASE_PAUSE,
            };
            return Some(Action::ChangePhase(phase));
        }
        if let Some(swing) = self.choose_attack(now, senses.position, &reachable) {
            let announcement = Action::Announce {
                attack: swing.attack.clone(),
                areas: swing.areas.clone(),
                strike_at: swing.strike_at,
            };
            self.state = State::Swinging(Box::new(swing));
            return Some(announcement);
        }
        self.approach(now, reachable[0].0.position)
    }

    fn prowl(
        &mut self,
        now: Tick,
        since: Tick,
        home: Point,
        senses: &Senses<'_, Id>,
    ) -> Option<Action<Id>> {
        let Prowl {
            breather,
            distance,
            pace,
        } = self.description.prowl?;
        if now < self.next_path.max(since + breather) {
            return None;
        }
        let reachable = senses.reachable(home, self.description.sight, self.description.leash);
        let watched = reachable.first()?.0.position;
        self.next_path = now + PROWL_INTERVAL;
        let angle = if self.circles_left {
            PROWL_ANGLE
        } else {
            -PROWL_ANGLE
        };
        let bearing = Direction::between(watched, senses.position).unwrap_or(Direction::SOUTH);
        Some(Action::Prowl {
            goal: watched.moved(bearing.turned(angle), distance),
            watched,
            pace,
        })
    }

    fn go_home(&mut self, now: Tick, home: Point, senses: &Senses<'_, Id>) -> Option<Action<Id>> {
        if std::mem::take(&mut self.engaged) {
            self.phase = 0;
            self.next_attack = 0;
            return Some(Action::GiveUp);
        }
        if senses.position.horizontal_distance(home) <= HOME_RADIUS {
            return None;
        }
        self.approach(now, home)
    }

    fn approach(&mut self, now: Tick, goal: Point) -> Option<Action<Id>> {
        if now < self.next_path {
            return None;
        }
        self.next_path = now + PATH_INTERVAL;
        Some(Action::Approach(goal))
    }

    /// The next phase only, so a very strong hit never skips one.
    fn due_phase(&self, health: f64) -> Option<usize> {
        let next = self.phase + 1;
        let phase = self.description.phases.get(next)?;
        (health <= phase.from_health).then_some(next)
    }

    fn choose_attack(
        &mut self,
        now: Tick,
        position: Point,
        reachable: &[(Target<Id>, f64)],
    ) -> Option<Swing<Id>> {
        let (nearest, distance) = &reachable[0];
        if (nearest.position.y - position.y).abs() > MAX_HEIGHT_DIFFERENCE {
            return None;
        }
        let Phase { attacks, .. } = &self.description.phases[self.phase];
        let index = (0..attacks.len())
            .map(|offset| (self.next_attack + offset) % attacks.len())
            .find(|index| {
                let attack = &attacks[*index];
                (attack.nearest..=attack.furthest).contains(distance)
            })?;
        let attack = attacks[index].clone();
        self.next_attack = index + 1;
        let facing = Direction::between(position, nearest.position).unwrap_or(Direction::SOUTH);
        let origins = match attack.aim {
            Aim::FromEnemy => vec![position],
            Aim::AtTarget => reachable
                .iter()
                .take(attack.marks.count(reachable.len()))
                .map(|(target, _)| target.position)
                .collect(),
        };
        let areas = origins
            .into_iter()
            .map(|origin| Area {
                shape: attack.shape,
                origin,
                facing,
            })
            .collect();
        Some(Swing {
            strike_at: now + attack.wind_up,
            attack,
            areas,
            caught: None,
        })
    }
}

impl<Id: Clone + PartialEq> Swing<Id> {
    /// Returns what happens and whether the attack is over.
    fn advance(&mut self, now: Tick, targets: &[Target<Id>]) -> (Option<Action<Id>>, bool) {
        let Some(caught) = &self.caught else {
            if now < self.strike_at {
                return (None, false);
            }
            self.strike_at = now;
            self.caught = Some(self.inside(targets));
            let strike = Action::Strike {
                attack: self.attack.clone(),
                areas: self.areas.clone(),
            };
            return (Some(strike), false);
        };
        if now < self.strike_at + LEAVING_TOLERANCE {
            return (None, false);
        }
        let victims: Vec<Id> = self
            .inside(targets)
            .into_iter()
            .filter(|id| caught.contains(id))
            .collect();
        let hit = (!victims.is_empty()).then(|| Action::Hit {
            attack: self.attack.clone(),
            victims,
        });
        (hit, true)
    }

    /// Everybody at most once, even where areas overlap.
    fn inside(&self, targets: &[Target<Id>]) -> Vec<Id> {
        targets
            .iter()
            .filter(|target| self.areas.iter().any(|area| area.contains(target.position)))
            .map(|target| target.id.clone())
            .collect()
    }
}
