//! Puts a figure into the world: after a login, a journey, or as a new one after a death.

use std::sync::Arc;

use figures::{
    protocol::{Action, Origin, Response},
    state::FigureState,
};
use pumpkin_plugin_api::{
    Player, TextComponent, player::JavaKickOptions, scheduler::schedule_delayed_task,
};

use crate::{
    Hub,
    convert::restore::{prepare_items, restore_belongings, restore_body},
    kit,
    level::{Level, Spot},
    roster::{Phase, Resident},
    saving::online_player,
    travel,
};

/// The server finishes a respawn a moment after it announces it.
const RESPAWN_TICKS: u64 = 5;
const UNREADABLE: &str = "Deine Figur konnte nicht geladen werden. Sie ist gespeichert und sicher.";
const NOT_ANSWERING: &str =
    "Neue Figuren sind gerade nicht möglich. Versuche es gleich noch einmal.";

pub enum Welcome {
    Figure,
    Elsewhere(String),
}

/// Asks the keeper for the figure of this account.
pub fn enter(hub: &Hub, player: &Player, account: &str) -> Result<Welcome, String> {
    let name = player.get_name();
    let request = Action::Enter {
        account: account.to_owned(),
        name: name.clone(),
    };
    match hub.keeper.act(request).map_err(|error| error.to_string())? {
        Response::Entered { figure, origin } => {
            let entity_id = player.as_entity().get_id().cast_signed();
            let resident = Resident::new(figure, name, entity_id, *origin);
            hub.roster
                .lock()
                .residents
                .insert(account.to_owned(), resident);
            Ok(Welcome::Figure)
        }
        Response::Elsewhere { level } => Ok(Welcome::Elsewhere(level)),
        other => Err(format!("{other:?}")),
    }
}

/// Fills the player with its figure. Until this is done, it can neither act nor be changed.
pub async fn settle(hub: &Hub, player: &Player, account: &str) {
    let (figure, origin) = {
        let mut presence = hub.roster.lock();
        let Some(resident) = presence.residents.get_mut(account) else {
            return;
        };
        let Phase::Arriving(origin) = &mut resident.phase else {
            return;
        };
        let Some(origin) = origin.take() else { return };
        (resident.figure, origin)
    };
    match *origin {
        Origin::Known(state) => {
            if let Err(error) = settle_known(hub, player, &state).await {
                tracing::error!("figure {figure} not restored: {error}");
                kick(player, UNREADABLE).await;
                return;
            }
        }
        Origin::New(heritage) => {
            place(player, &Level::start_spot()).await;
            kit::equip(player, figure, hub.level.tokens_in_kit, &heritage).await;
        }
    }
    if let Some(resident) = hub.roster.lock().residents.get_mut(account) {
        resident.phase = Phase::Active;
        resident.stored = None;
    }
    player.set_invulnerable(false);
    hub.saving.request();
}

pub fn begin_new_life_later(hub: &Arc<Hub>, account: String) {
    let hub = Arc::clone(hub);
    schedule_delayed_task(RESPAWN_TICKS, move |server| async move {
        if !hub.roster.lock().fallen.remove(&account) {
            return;
        }
        let Some(player) = online_player(&server, &account) else {
            return;
        };
        match enter(&hub, &player, &account) {
            Ok(Welcome::Figure) => settle(&hub, &player, &account).await,
            Ok(Welcome::Elsewhere(level)) => {
                travel::forward(&hub, &player, account, level).await;
            }
            Err(error) => {
                tracing::warn!("no new figure for {account}: {error}");
                kick(&player, NOT_ANSWERING).await;
            }
        }
    });
}

pub async fn place(player: &Player, spot: &Spot) {
    let world = player.get_world();
    player
        .teleport(spot.position, Some(spot.yaw), Some(spot.pitch), world)
        .await;
}

async fn settle_known(hub: &Hub, player: &Player, state: &FigureState) -> Result<(), String> {
    let items = prepare_items(&state.belongings)?;
    place(player, &hub.level.spot(&state.body.place)).await;
    restore_belongings(player, &state.belongings, items).await;
    restore_body(player, &state.body).await;
    Ok(())
}

async fn kick(player: &Player, reason: &str) {
    if let Some(java) = player.as_java() {
        java.kick(JavaKickOptions::new(TextComponent::text(reason)))
            .await;
    }
}
