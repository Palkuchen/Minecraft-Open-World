//! One figure from its birth to its death, and the next one of the same player.

use std::time::Duration;

use azalea::{BlockPos, registry::builtin::ItemKind};
use eyre::{Result, eyre};
use figures::custody::Custody;
use tokio::time::sleep;

use super::wait_until_saved;
use crate::{
    bot::Bot,
    ledger::Ledger,
    report::Report,
    stack::Stack,
    world::{FIRST_TOKEN_SLOT, PROXY_ADDRESS, Side, TOKENS_IN_KIT},
};

const SETTLE: Duration = Duration::from_secs(1);
const SAVE_TIMEOUT: Duration = Duration::from_secs(12);
const NEW_LIFE_TIMEOUT: Duration = Duration::from_secs(10);
const JOIN_TIMEOUT: Duration = Duration::from_secs(20);
const ENDER_CHEST: BlockPos = BlockPos::new(2, 64, 2);
const GROUND: BlockPos = BlockPos::new(1, 63, 1);
/// The first hotbar slot after the 27 slots of a chest and the 27 slots of the inventory.
const FIRST_HOTBAR_SLOT_IN_CHEST: usize = 54;
const FIRST_HOTBAR_SLOT: usize = 36;
const LETHAL: &str = "1000";

pub async fn run(stack: &Stack, report: &mut Report) -> Result<()> {
    let mut bot = Bot::joined("Leben", PROXY_ADDRESS).await?;
    sleep(SETTLE).await;
    let kit = bot.tokens()?;
    report.check(
        "a new figure has its kit",
        kit.len() == usize::from(TOKENS_IN_KIT) && bot.count_of(ItemKind::IronSword)? == 1,
        format!("{kit:?}, health {}", bot.health()?),
    );

    store_one(stack, &bot).await?;
    refuse_crafting(&bot, report).await?;
    refuse_mining(&bot, report).await?;

    survive_on_ground(stack, &bot, report).await?;
    return_after_crash(stack, &mut bot, report).await?;

    let before = (bot.tokens()?, bot.position()?);
    bot.leave().await;
    let uuid = bot.uuid();
    let took = wait_until_saved(stack, "the figure rests", SAVE_TIMEOUT, |ledger| {
        ledger
            .figure_of(&uuid)
            .is_some_and(|figure| matches!(figure.custody, Custody::Resting { .. }))
    })
    .await?;
    bot.join().await?;
    sleep(SETTLE).await;
    report.check(
        "a figure outside of combat leaves at once and comes back unchanged",
        bot.tokens()? == before.0 && bot.position()?.distance_to(before.1) < 1.0,
        format!(
            "saved {took:?} after the connection was closed, {:?} became {:?}",
            before,
            (bot.tokens()?, bot.position()?)
        ),
    );

    bot.switch_from(Side::A).await?;
    sleep(SETTLE).await;
    report.check(
        "the figure keeps everything through the gate",
        bot.tokens()? == before.0,
        format!("{:?}", bot.tokens()?),
    );

    let before = (bot.tokens()?, bot.position()?);
    bot.leave().await;
    bot.join().await?;
    sleep(SETTLE).await;
    report.check(
        "a player comes back on the level where it left",
        bot.tokens()? == before.0 && bot.position()?.distance_to(before.1) < 1.0,
        format!("{:?}", bot.position()?),
    );

    die_and_begin_again(stack, report, &mut bot).await
}

async fn store_one(stack: &Stack, bot: &Bot) -> Result<()> {
    let BlockPos { x, y, z } = ENDER_CHEST;
    stack.command(
        Side::A.level(),
        &format!("setblock {x} {y} {z} minecraft:ender_chest"),
    )?;
    sleep(SETTLE).await;
    let chest = bot
        .client()?
        .open_container_at(ENDER_CHEST)
        .await?
        .ok_or_else(|| eyre!("the ender chest did not open"))?;
    chest.shift_click(FIRST_HOTBAR_SLOT_IN_CHEST + usize::from(FIRST_TOKEN_SLOT));
    sleep(SETTLE).await;
    chest.close();
    let uuid = bot.uuid();
    wait_until_saved(stack, "an item in the storage", SAVE_TIMEOUT, |ledger| {
        ledger
            .figure_of(&uuid)
            .is_some_and(|figure| figure.belongings.storage.len() == 1)
    })
    .await?;
    Ok(())
}

/// Items in the crafting grid are not part of a checkpoint, so the grid stays closed.
async fn refuse_crafting(bot: &Bot, report: &mut Report) -> Result<()> {
    let before = bot.tokens()?;
    let inventory = bot
        .client()?
        .open_inventory()?
        .ok_or_else(|| eyre!("no inventory"))?;
    inventory.left_click(FIRST_HOTBAR_SLOT + 2);
    inventory.left_click(1usize);
    sleep(SETTLE).await;
    let grid = bot.items()?.get(1).cloned().unwrap_or_default();
    report.check(
        "the crafting grid takes nothing",
        grid.is_empty(),
        format!("{grid:?}"),
    );
    inventory.left_click(FIRST_HOTBAR_SLOT + 2);
    inventory.close();
    sleep(SETTLE).await;
    report.check(
        "no item is lost by that",
        bot.tokens()? == before,
        format!("{:?}", bot.tokens()?),
    );
    Ok(())
}

/// Pumpkin lets a sword sweep damage items on the ground, and they would break.
async fn survive_on_ground(stack: &Stack, bot: &Bot, report: &mut Report) -> Result<()> {
    bot.throw(FIRST_TOKEN_SLOT + 1).await?;
    sleep(SETTLE).await;
    let lies_there = bot.tokens_on_ground()?;
    stack.command(
        Side::A.level(),
        "damage @e[type=minecraft:item,limit=1] 1000 minecraft:player_attack",
    )?;
    sleep(SETTLE).await;
    let is_still_there = lies_there.len() == 1 && bot.tokens_on_ground()? == lies_there;
    report.check(
        "an item on the ground cannot be destroyed",
        is_still_there,
        format!("{lies_there:?}"),
    );
    let spot = bot.nearest_item()?.ok_or_else(|| eyre!("no item"))?;
    bot.walk_onto(BlockPos::from(spot))?;
    bot.wait_for("the item", SAVE_TIMEOUT, |bot| {
        bot.tokens_on_ground().is_ok_and(|tokens| tokens.is_empty())
    })
    .await?;
    bot.stop();
    sleep(SETTLE).await;
    Ok(())
}

/// What lay on the ground when the level crashed lies there again, visible and for the taking.
async fn return_after_crash(stack: &Stack, bot: &mut Bot, report: &mut Report) -> Result<()> {
    let level = Side::A.level();
    bot.throw(FIRST_TOKEN_SLOT + 2).await?;
    wait_until_saved(stack, "an item on the ground", SAVE_TIMEOUT, |ledger| {
        ledger.tokens_on_ground(level).len() == 1
    })
    .await?;
    let saved = Ledger::read(&stack.database())?.tokens_on_ground(level);
    stack.service("kill", level)?;
    stack.service("start", level)?;
    bot.join_within(JOIN_TIMEOUT).await?;
    sleep(SETTLE).await;
    let seen = bot.tokens_on_ground()?;
    report.check(
        "an item on the ground is there again after a crash",
        seen == saved,
        format!("{seen:?}"),
    );
    let spot = bot.nearest_item()?.ok_or_else(|| eyre!("no item"))?;
    bot.walk_onto(BlockPos::from(spot))?;
    wait_until_saved(stack, "the item with its figure", SAVE_TIMEOUT, |ledger| {
        ledger.tokens_on_ground(level).is_empty()
    })
    .await?;
    bot.stop();
    sleep(SETTLE).await;
    report.check(
        "it can be picked up again",
        saved.is_subset(&bot.tokens()?),
        format!("{:?}", bot.tokens()?),
    );
    Ok(())
}

async fn refuse_mining(bot: &Bot, report: &mut Report) -> Result<()> {
    let client = bot.client()?;
    client.start_mining(GROUND);
    sleep(SETTLE * 3).await;
    let block = client.world()?.read().get_block_state(GROUND);
    let is_there = block.is_some_and(|block| !block.is_air());
    report.check(
        "the ground cannot be broken",
        is_there,
        format!("{block:?}"),
    );
    Ok(())
}

async fn die_and_begin_again(stack: &Stack, report: &mut Report, bot: &mut Bot) -> Result<()> {
    let uuid = bot.uuid();
    let ledger = Ledger::read(&stack.database())?;
    let old = ledger.figure_of(&uuid).ok_or_else(|| eyre!("no figure"))?;
    let old_id = old.id;
    stack.command(Side::B.level(), &format!("damage {} {LETHAL}", bot.name))?;
    bot.wait_for("its death", NEW_LIFE_TIMEOUT, |bot| bot.diary().deaths > 0)
        .await?;
    let took = wait_until_saved(stack, "the new figure", NEW_LIFE_TIMEOUT, |ledger| {
        ledger
            .figure_of(&uuid)
            .is_some_and(|figure| figure.id != old_id)
    })
    .await?;
    let ledger = Ledger::read(&stack.database())?;
    let death = ledger.deaths.iter().find(|death| death.figure == old_id);
    report.check(
        "a normal death counts and the next figure begins at once",
        death.is_some_and(|death| death.is_counted),
        format!("{took:?} after the death, on the other level"),
    );
    let lost = death.and_then(|death| death.lost.as_ref());
    report.check(
        "the death log knows what was lost, including the storage",
        lost.is_some_and(|lost| lost.storage.len() == 1 && !lost.inventory.is_empty()),
        format!("{:?}", death.map(|death| &death.report)),
    );
    let chat = bot.diary().chat.join(" | ");
    report.check(
        "the player reads why it died and what is lost",
        chat.contains("ist gefallen") && chat.contains("Verloren"),
        chat,
    );

    // Azalea falls through the ground after a respawn, the normal client does not.
    bot.join_within(JOIN_TIMEOUT).await?;
    sleep(SETTLE).await;
    let tokens = bot.tokens()?;
    let is_new = tokens.len() == usize::from(TOKENS_IN_KIT)
        && tokens
            .iter()
            .all(|name| !name.contains(&format!(" {old_id}-")));
    report.check(
        "the new figure owns only its own kit",
        is_new,
        format!("{tokens:?}"),
    );
    let problems = Ledger::read(&stack.database())?.audit();
    report.check(
        "no item is missing or doubled",
        problems.is_empty(),
        problems.join("; "),
    );
    Ok(())
}
