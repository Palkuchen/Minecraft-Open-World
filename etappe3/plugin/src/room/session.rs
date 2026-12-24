use std::{collections::HashMap, sync::Arc};

use combat_rules::{Tick, retreat::Retreat};
use pumpkin_plugin_api::{
    TextComponent,
    boss_bar::{BossBar, BossBarColor, BossBarDivision},
    common::Position,
};

use super::plan;
use crate::{convert::point, enemies::Watched};

/// Four seconds, as long as one or two attacks of the boss.
const RETREAT_TIME: Tick = 80;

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
}

/// One fight in the room, from entering to leaving.
pub struct Session {
    pub stage: Stage,
    pub bar: Arc<BossBar>,
    /// What the bar shows of the boss.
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
    pub fn new(boss: &str, opens_at: Tick) -> Self {
        Self {
            stage: Stage::Opening(opens_at),
            bar: Arc::new(BossBar::new(
                TextComponent::text(boss),
                BossBarColor::Yellow,
                BossBarDivision::Notches10,
            )),
            shown: None,
            members: HashMap::new(),
        }
    }

    pub fn admit(&mut self, player: String, origin: Position, now: Tick) {
        let retreat = Retreat::new(now, RETREAT_TIME);
        self.members.insert(player, Member { origin, retreat });
    }

    pub const fn has_seen_boss(&self) -> bool {
        self.shown.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Players who are no longer on the server have left the fight.
    pub fn keep_only(&mut self, online: &[String]) {
        self.members.retain(|member, _| online.contains(member));
    }

    /// Returns nothing for players who do not take part.
    pub fn follow(
        &mut self,
        player: &str,
        place: Position,
        is_alive: bool,
        now: Tick,
    ) -> Option<Step> {
        let member = self.members.get_mut(player)?;
        let place = point(place);
        let step = if !is_alive || !plan::contains(place) {
            Step::Gone
        } else {
            member.retreat.update(now, plan::is_at_exit(place));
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
