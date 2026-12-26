use std::{collections::HashMap, sync::Arc};

use combat_rules::{Tick, enemy::Description, retreat::Retreat};
use pumpkin_plugin_api::common::Position;

use super::{display::Display, plan::Plan};
use crate::{convert::point, enemies::Watched};

/// Four seconds, as long as one or two attacks of the boss.
const RETREAT_TIME: Tick = 80;
/// A stand-in appears a moment after its player is gone.
const STAND_IN_DELAY: Tick = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The boss appears at this tick.
    Opening(Tick),
    /// The boss is there or appears in a moment.
    Fighting,
    /// The boss is beaten. Everybody goes back at this tick.
    Leaving(Tick),
}

/// Somebody in the room.
struct Member {
    /// Where they came from and go back to.
    origin: Position,
    retreat: Retreat,
    last_seen: Tick,
    /// The connection broke, and only the stand-in is here.
    is_away: bool,
}

/// One fight in the room, from entering to leaving.
pub struct Session {
    pub stage: Stage,
    pub display: Arc<Display>,
    /// What the display shows of the boss.
    pub shown: Option<Watched>,
    members: HashMap<String, Member>,
}

/// What a member does next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Stays {
        retreat: f64,
    },
    /// They died or left the room in another way.
    Gone,
    GoesBack(Position),
}

impl Session {
    pub fn new(boss: Arc<Description>, opens_at: Tick) -> Self {
        Self {
            stage: Stage::Opening(opens_at),
            display: Arc::new(Display::new(boss)),
            shown: None,
            members: HashMap::new(),
        }
    }

    pub fn admit(&mut self, player: String, origin: Position, now: Tick) {
        let retreat = Retreat::new(now, RETREAT_TIME);
        self.members.insert(
            player,
            Member {
                origin,
                retreat,
                last_seen: now,
                is_away: false,
            },
        );
    }

    pub const fn has_seen_boss(&self) -> bool {
        self.shown.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Players who are neither online nor have a stand-in have left the fight.
    pub fn count_present(&mut self, online: &[String], stand_ins: &[String], now: Tick) {
        self.members.retain(|name, member| {
            let is_online = online.contains(name);
            member.is_away |= !is_online;
            if is_online || stand_ins.contains(name) {
                member.last_seen = now;
            }
            now - member.last_seen <= STAND_IN_DELAY
        });
    }

    /// Lets somebody in who came back or never left properly. Returns whether they were missing.
    pub fn readmit(
        &mut self,
        player: String,
        way_out: impl FnOnce() -> Position,
        now: Tick,
    ) -> bool {
        if matches!(self.stage, Stage::Leaving(_)) {
            return false;
        }
        match self.members.get_mut(&player) {
            Some(member) => std::mem::take(&mut member.is_away),
            None => {
                self.admit(player, way_out(), now);
                true
            }
        }
    }

    /// Returns nothing for players who do not take part.
    pub fn follow(
        &mut self,
        plan: &Plan,
        player: &str,
        place: Position,
        is_alive: bool,
        now: Tick,
    ) -> Option<Step> {
        let member = self.members.get_mut(player)?;
        let place = point(place);
        let step = if !is_alive || !plan.contains(place) {
            Step::Gone
        } else {
            member.retreat.update(now, plan.is_at_exit(place));
            let is_over = matches!(self.stage, Stage::Leaving(at) if now >= at);
            if is_over || member.retreat.is_done() {
                Step::GoesBack(member.origin)
            } else {
                Step::Stays {
                    retreat: member.retreat.progress(),
                }
            }
        };
        if !matches!(step, Step::Stays { .. }) {
            self.members.remove(player);
        }
        Some(step)
    }
}
