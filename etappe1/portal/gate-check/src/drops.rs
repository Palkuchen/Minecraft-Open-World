//! Throws items away around the moment of crossing and counts whether any vanish or double.

use azalea::{
    BlockPos, Vec3, WalkDirection,
    core::direction::Direction,
    ecs::query::With,
    entity::metadata::{Item, ItemItem},
    prelude::*,
    protocol::packets::game::s_player_action::{Action, ServerboundPlayerAction},
    registry::builtin::ItemKind,
};

use crate::geometry::Side;

/// Items on the ground reach the client some ticks after the level itself.
const SETTLE_TICKS: u32 = 60;
const WALKED_PER_TICK: f64 = 0.216;
const BREAD_SLOT: u8 = 4;
const BREAD_TOTAL: i32 = 5;
const TIMEOUT_TICKS: u32 = 400;
/// When to throw, in ticks after the figure entered the gate, once per crossing.
/// The last crossings throw nothing, so both levels have been counted after their last throw.
const THROW_TICKS: [Option<i32>; 8] = [
    Some(-1),
    Some(0),
    Some(1),
    Some(1),
    Some(0),
    Some(-1),
    None,
    None,
];

#[derive(Default)]
pub struct Drops {
    pub problems: usize,
    pub is_finished: bool,
    crossings: usize,
    ticks: u32,
    has_thrown: bool,
    ticks_in_gate: i32,
    on_ground: [i32; 2],
}

impl Drops {
    pub fn tick(&mut self, bot: &Client) -> eyre::Result<()> {
        self.ticks += 1;
        if self.ticks < SETTLE_TICKS {
            return Ok(());
        }
        let position = bot.position()?;
        let side = Side::after(self.crossings);
        if self.ticks_in_gate == 0 {
            self.on_ground[usize::from(side == Side::B)] = bread_on_ground(bot)?;
        }
        if self.ticks == SETTLE_TICKS {
            self.count(bot)?;
            if self.crossings == THROW_TICKS.len() {
                self.is_finished = true;
                return Ok(());
            }
            bot.set_selected_hotbar_slot(BREAD_SLOT);
            bot.set_direction(side.yaw_to_gate(), 0.0)?;
            bot.walk(WalkDirection::Forward);
        }
        self.throw_on_time(bot, side, position);
        if self.ticks_in_gate > 0 && side.other().is_at_arrival(position) {
            bot.walk(WalkDirection::None);
            self.crossings += 1;
            self.ticks = 0;
            self.ticks_in_gate = 0;
            self.has_thrown = false;
        } else if self.ticks > TIMEOUT_TICKS {
            self.report(format!("stuck at {position:?}"));
            self.is_finished = true;
        }
        Ok(())
    }

    fn throw_on_time(&mut self, bot: &Client, side: Side, position: Vec3) {
        if self.ticks_in_gate > 0 || side.is_in_gate(position) {
            self.ticks_in_gate += 1;
        }
        let Some(throw_tick) = THROW_TICKS.get(self.crossings).copied().flatten() else {
            return;
        };
        let is_due = if throw_tick < 0 {
            side.distance_to_gate(position) <= WALKED_PER_TICK * f64::from(-throw_tick)
        } else {
            self.ticks_in_gate > throw_tick
        };
        if is_due && !self.has_thrown {
            self.has_thrown = true;
            bot.write_packet(ServerboundPlayerAction {
                action: Action::DropItem,
                pos: BlockPos::new(0, 0, 0),
                direction: Direction::Down,
                seq: 0,
            });
        }
    }

    fn count(&mut self, bot: &Client) -> eyre::Result<()> {
        let carried: i32 = bot
            .menu()?
            .slots()
            .iter()
            .filter(|item| item.kind() == ItemKind::Bread)
            .map(|item| item.count())
            .sum();
        let [on_a, on_b] = self.on_ground;
        println!(
            "after {} crossings: {carried} carried, {on_a} on A, {on_b} on B",
            self.crossings
        );
        if self.crossings == THROW_TICKS.len() && carried + on_a + on_b != BREAD_TOTAL {
            self.report(format!("expected {BREAD_TOTAL} bread in total"));
        }
        Ok(())
    }

    pub fn report(&mut self, problem: String) {
        println!("problem: {problem}");
        self.problems += 1;
    }
}

fn bread_on_ground(bot: &Client) -> eyre::Result<i32> {
    let mut on_ground = 0;
    for entity in bot.nearest_entities::<With<Item>>()? {
        let item = entity.component::<ItemItem>()?;
        if item.kind() == ItemKind::Bread {
            on_ground += item.count();
        }
    }
    Ok(on_ground)
}
