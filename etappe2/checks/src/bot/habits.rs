//! What a bot can do.

use std::time::Duration;

use azalea::{
    BlockPos, Vec3,
    core::direction::Direction,
    pathfinder::{
        PathfinderClientExt, PathfinderOpts,
        goals::{BlockPosGoal, RadiusGoal},
    },
    protocol::packets::game::s_player_action::{Action, ServerboundPlayerAction},
};
use eyre::Result;
use tokio::time::{Instant, sleep};

use super::Bot;
use crate::world::Side;

/// The client tells the server about a new slot only at the end of its tick.
const SLOT_CHANGE: Duration = Duration::from_millis(100);
const SWORD_SLOT: u8 = 0;
const ATTACK_RANGE: f64 = 3.0;
const APPROACH_RADIUS: f32 = 1.5;
const DECISION_INTERVAL: Duration = Duration::from_millis(50);
const SWITCH_TIMEOUT: Duration = Duration::from_secs(20);

impl Bot {
    pub fn walk_onto(&self, block: BlockPos) -> Result<()> {
        let options = PathfinderOpts::new().allow_mining(false);
        self.client()?
            .start_goto_with_opts(BlockPosGoal(block), options);
        Ok(())
    }

    pub fn walk_near(&self, target: Vec3) -> Result<()> {
        let goal = RadiusGoal {
            pos: target,
            radius: APPROACH_RADIUS,
        };
        let options = PathfinderOpts::new().allow_mining(false);
        self.client()?.start_goto_with_opts(goal, options);
        Ok(())
    }

    pub fn stop(&self) {
        if let Ok(client) = self.client() {
            client.stop_pathfinding();
        }
    }

    /// Walks through the gate and waits until the other level is there.
    pub async fn switch_from(&self, side: Side) -> Result<()> {
        let arrivals = self.diary().arrivals;
        self.walk_onto(side.gate())?;
        self.wait_for("the other level", SWITCH_TIMEOUT, |bot| {
            bot.diary().arrivals > arrivals
        })
        .await?;
        self.stop();
        Ok(())
    }

    /// Azalea panics if the slot changes while the client has no inventory, as between two levels.
    fn hold(&self, slot: u8) -> Result<()> {
        self.items()?;
        self.client()?.set_selected_hotbar_slot(slot);
        Ok(())
    }

    /// Throws one item of a hotbar slot on the ground.
    pub async fn throw(&self, slot: u8) -> Result<()> {
        let client = self.client()?;
        self.hold(slot)?;
        sleep(SLOT_CHANGE).await;
        client.write_packet(ServerboundPlayerAction {
            action: Action::DropItem,
            pos: BlockPos::new(0, 0, 0),
            direction: Direction::Down,
            seq: 0,
        });
        Ok(())
    }

    /// Chases the nearest monster and hits it with the sword whenever the attack is charged.
    pub async fn fight(&self, duration: Duration) {
        let _ = self.hold(SWORD_SLOT);
        let deadline = Instant::now() + duration;
        while Instant::now() < deadline && self.is_online() {
            // Position and health are missing for a moment while a bot changes levels.
            let _ = self.fight_step();
            sleep(DECISION_INTERVAL).await;
        }
        self.stop();
    }

    fn fight_step(&self) -> Result<()> {
        let Some(monster) = self.nearest_monster()? else {
            return Ok(());
        };
        let target = monster.position()?;
        let client = self.client()?;
        if self.position()?.distance_to(target) > ATTACK_RANGE {
            if client.is_goto_target_reached() {
                self.walk_near(target)?;
            }
        } else if !client.has_attack_cooldown() {
            monster.look_at()?;
            monster.attack();
        }
        Ok(())
    }
}
