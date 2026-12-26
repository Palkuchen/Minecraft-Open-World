use std::time::Duration;

use azalea::{
    BlockPos, Vec3,
    ecs::prelude::{With, Without},
    entity::{LocalEntity, Position, metadata::Player},
};
use eyre::{Result, eyre};
use tokio::time::sleep;

use super::{
    Journey, SETTLE_TIME,
    places::{ARRIVAL_IN_LAND, ARRIVAL_IN_TOWN, BEFORE_TOWN_GATE, FERRY, LAND_GATE, TOWN_GATE},
};
use crate::{
    bot::{BotGroup, TestBot},
    report::Report,
};

/** Three weapons and bread. */
const KIT_SLOTS: usize = 4;
const TOLERANCE: f64 = 1.5;
const LEVER: BlockPos = BlockPos::new(2, 65, 2);
const LEVER_STATE: &str = "minecraft:lever[face=floor,facing=north,powered=false]";
const BLOWS: usize = 3;
const FULL_HEALTH: f32 = 20.0;
const LOAD_TIME: Duration = Duration::from_secs(2);

/** A new figure on the ferry, the locked town, and the gate in both directions. */
pub async fn check(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    check_new_figure(bot, "a new figure begins on the ferry with its kit", report)?;
    check_lever(journey, bot, report).await?;
    check_peace(journey, bot, report).await?;

    let items = bot.items()?;
    journey.move_to(&journey.town, BEFORE_TOWN_GATE)?;
    sleep(LOAD_TIME).await;
    journey.walk_through(bot, TOWN_GATE).await?;
    let there = is_at(bot, ARRIVAL_IN_LAND)? && bot.items()? == items;
    let first = bot.position()?;
    journey.walk_through(bot, LAND_GATE).await?;
    let back = is_at(bot, ARRIVAL_IN_TOWN)? && bot.items()? == items;
    let second = bot.position()?;
    report.check(
        "the gates lead to the land and back with everything",
        there && back,
        format!("arrived at {first:?}, then at {second:?}"),
    );
    journey.walk_through(bot, TOWN_GATE).await
}

pub fn check_new_figure(bot: &TestBot, case: &str, report: &mut Report) -> Result<()> {
    let (items, place) = (bot.items()?, bot.position()?);
    report.check(
        case,
        is_at(bot, FERRY)? && items.len() == KIT_SLOTS,
        format!("{} filled slots at {place:?}", items.len()),
    );
    Ok(())
}

async fn check_lever(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    let BlockPos { x, y, z } = LEVER;
    let state = |bot: &TestBot| -> Result<String> {
        let world = bot.client.world()?;
        let block = world.read().get_block_state(LEVER);
        Ok(format!("{block:?}"))
    };
    journey
        .town
        .command(&format!("setblock {x} {y} {z} {LEVER_STATE}"))?;
    sleep(SETTLE_TIME).await;
    let before = state(bot)?;
    bot.client.block_interact(LEVER);
    sleep(SETTLE_TIME).await;
    let after = state(bot)?;
    journey.town.command(&format!("setblock {x} {y} {z} air"))?;
    report.check(
        "nobody can change the decoration",
        before == after && before.to_lowercase().contains("lever"),
        after,
    );
    Ok(())
}

/** Figures die for good, so other players must not be able to hurt them. */
async fn check_peace(journey: &Journey, bot: &TestBot, report: &mut Report) -> Result<()> {
    let friend = BotGroup::default()
        .join(&format!("Freund{}", std::process::id()), &journey.address)
        .await?;
    sleep(SETTLE_TIME).await;
    let name = &friend.name;
    let target = bot
        .client
        .nearest_entity_by::<&Position, (With<Player>, Without<LocalEntity>)>(|_: &Position| true)?
        .ok_or_else(|| eyre!("{name} is not in sight"))?;
    for _ in 0..BLOWS {
        target.look_at()?;
        target.attack();
        sleep(SETTLE_TIME).await;
    }
    let health = friend.health()?;
    friend.client.disconnect();
    report.check(
        "players cannot hurt each other",
        health >= FULL_HEALTH,
        format!("health {health} after {BLOWS} blows"),
    );
    Ok(())
}

fn is_at(bot: &TestBot, place: Vec3) -> Result<bool> {
    Ok(bot.position()?.distance_to(place) < TOLERANCE)
}
