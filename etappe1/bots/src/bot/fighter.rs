use std::time::Duration;

use azalea::{
    EntityRef, Vec3,
    ecs::prelude::{With, Without},
    entity::{
        Dead, LocalEntity, Position,
        metadata::{AbstractCreature, AbstractMonster},
    },
    pathfinder::{PathfinderClientExt, PathfinderOpts, goals::RadiusGoal},
};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::TestBot;

const ATTACK_RANGE: f64 = 3.0;
const APPROACH_RADIUS: f32 = 2.0;
const DECISION_INTERVAL: Duration = Duration::from_millis(50);

/** Chases the nearest monster and hits it whenever the attack is charged. */
pub struct Fighter<'a> {
    bot: &'a TestBot,
    pub hits: usize,
}

impl<'a> Fighter<'a> {
    pub fn new(bot: &'a TestBot) -> Self {
        Self { bot, hits: 0 }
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
        self.bot.client.stop_pathfinding();
        Ok(())
    }

    pub fn nearest_monster(bot: &TestBot) -> Result<Option<EntityRef>> {
        Ok(bot.client.nearest_entity_by::<&Position, (
            With<AbstractMonster>,
            Without<LocalEntity>,
            Without<Dead>,
        )>(|_: &Position| true)?)
    }

    pub fn nearest_creature(bot: &TestBot) -> Result<Option<EntityRef>> {
        Ok(bot.client.nearest_entity_by::<&Position, (
            With<AbstractCreature>,
            Without<LocalEntity>,
            Without<Dead>,
        )>(|_: &Position| true)?)
    }

    fn step(&mut self) -> Result<()> {
        let Some(monster) = Self::nearest_monster(self.bot)? else {
            return Ok(());
        };
        let target = monster.position()?;
        if self.bot.position()?.distance_to(target) > ATTACK_RANGE {
            self.approach(target);
        } else if !self.bot.client.has_attack_cooldown() {
            monster.look_at()?;
            monster.attack();
            self.hits += 1;
        }
        Ok(())
    }

    fn approach(&self, target: Vec3) {
        if self.bot.client.is_goto_target_reached() {
            self.bot.client.start_goto_with_opts(
                RadiusGoal {
                    pos: target,
                    radius: APPROACH_RADIUS,
                },
                PathfinderOpts::new().allow_mining(false),
            );
        }
    }
}
