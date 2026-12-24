use std::time::Duration;

use azalea::{
    EntityRef, SprintDirection, Vec3, WalkDirection,
    core::{direction::Direction, position::BlockPos},
    protocol::packets::game::{
        ServerboundPlayerAction, ServerboundUseItem, s_interact::InteractionHand,
        s_player_action::Action,
    },
};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::{Arms, Fighter, Mark, TestBot};

const DECISION_INTERVAL: Duration = Duration::from_millis(50);
/** Stays this much closer than the weapon reaches. */
const REACH_MARGIN: f64 = 0.2;
const SAFE_DISTANCE: f64 = 0.7;
const SAFETY_MARGIN: f64 = 1.2;
/** Deeper inside an area, walking is not enough. */
const DASH_DEPTH: f64 = 2.0;
/** Long enough for the server to notice a held key. */
const KEY_TIME: Duration = Duration::from_millis(120);
const DASH_PAUSE: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tactics {
    LeavesMarks,
    StandsStill,
}

/** Fights with the combat plugin. It only knows what its own client received. */
pub struct Duelist<'a> {
    bot: &'a TestBot,
    tactics: Tactics,
    arms: Arms,
    next_strike: Instant,
    next_dash: Instant,
    pub strikes: usize,
    pub dashes: usize,
}

impl<'a> Duelist<'a> {
    pub fn new(bot: &'a TestBot, tactics: Tactics, arms: Arms) -> Self {
        Self {
            bot,
            tactics,
            arms,
            next_strike: Instant::now(),
            next_dash: Instant::now(),
            strikes: 0,
            dashes: 0,
        }
    }

    pub async fn fight_until(
        &mut self,
        deadline: Instant,
        finished: impl Fn(&TestBot) -> bool,
    ) -> Result<()> {
        while Instant::now() < deadline && !finished(self.bot) {
            if self.bot.counts().disconnected.is_some() {
                break;
            }
            // Position and health are missing for a moment while the bot respawns.
            let _ = self.step();
            sleep(DECISION_INTERVAL).await;
        }
        self.bot.client.walk(WalkDirection::None);
        Ok(())
    }

    fn step(&mut self) -> Result<()> {
        let position = self.bot.position()?;
        let marks = Mark::seen_by(self.bot)?;
        let deepest = marks
            .iter()
            .max_by(|a, b| a.depth(position).total_cmp(&b.depth(position)));
        if self.tactics == Tactics::LeavesMarks
            && let Some(mark) = deepest
            && mark.depth(position) > -SAFE_DISTANCE
        {
            self.leave(mark, position)?;
            return Ok(());
        }
        let Some(enemy) = Fighter::nearest_creature(self.bot)? else {
            self.bot.client.walk(WalkDirection::None);
            return Ok(());
        };
        self.engage(&enemy, position, marks.is_empty())
    }

    fn leave(&mut self, mark: &Mark, position: Vec3) -> Result<()> {
        look_along(self.bot, position, mark.way_out(position, SAFETY_MARGIN))?;
        self.bot.client.sprint(SprintDirection::Forward);
        if mark.depth(position) > DASH_DEPTH && Instant::now() >= self.next_dash {
            press_dodge(self.bot);
            self.dashes += 1;
            self.next_dash = Instant::now() + DASH_PAUSE;
        }
        Ok(())
    }

    fn engage(&mut self, enemy: &EntityRef, position: Vec3, is_clear: bool) -> Result<()> {
        let target = enemy.position()?;
        enemy.look_at()?;
        if position.distance_to(target) > self.arms.reach - REACH_MARGIN {
            let may_walk = self.tactics == Tactics::LeavesMarks && is_clear;
            self.bot.client.walk(if may_walk {
                WalkDirection::Forward
            } else {
                WalkDirection::None
            });
            return Ok(());
        }
        self.bot.client.walk(WalkDirection::None);
        if Instant::now() >= self.next_strike {
            enemy.attack();
            self.strikes += 1;
            self.next_strike = Instant::now() + self.arms.rhythm;
        }
        Ok(())
    }
}

/**
 * The swap key of a normal client. Minecraft 26.4 inserted an action before it that Azalea 0.17.0
 * does not know, so its next one carries the right number.
 */
pub fn press_dodge(bot: &TestBot) {
    bot.client.write_packet(ServerboundPlayerAction {
        action: Action::Stab,
        pos: BlockPos::new(0, 0, 0),
        direction: Direction::Down,
        seq: 0,
    });
}

/** The use key, by default together with the sneak key. */
pub async fn press_surge(bot: &TestBot, sneaking: bool) -> Result<()> {
    bot.client.set_crouching(sneaking)?;
    sleep(KEY_TIME).await;
    let look = bot.client.direction()?;
    bot.client.write_packet(ServerboundUseItem {
        hand: InteractionHand::MainHand,
        seq: 0,
        y_rot: look.y_rot(),
        x_rot: look.x_rot(),
    });
    sleep(KEY_TIME).await;
    Ok(bot.client.set_crouching(false)?)
}

fn look_along(bot: &TestBot, from: Vec3, to: Vec3) -> Result<()> {
    let yaw = (from.x - to.x).atan2(to.z - from.z).to_degrees();
    bot.client.set_direction(yaw as f32, 0.0)?;
    Ok(())
}
