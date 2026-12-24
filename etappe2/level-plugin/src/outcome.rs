//! What happens in the game once a checkpoint is saved. Nothing final happens before.

use std::sync::Arc;

use figures::{
    checkpoint::{Checkpoint, Fate, FigureEntry},
    state::{Belongings, FigureId},
};
use pumpkin_plugin_api::{Server, TextComponent};

use crate::{
    Hub, arrival,
    convert::restore::strip,
    roster::{Phase, Presence, Resident},
    saving::online_player,
    travel,
};

pub async fn apply(hub: &Arc<Hub>, server: &Server, checkpoint: Checkpoint) {
    for entry in checkpoint.figures {
        let Some(account) = account_of(&hub.roster.lock(), entry.figure) else {
            continue;
        };
        match &entry.fate {
            Fate::Stays => remember_body(hub, &account, entry),
            Fate::Leaves => {
                hub.roster.lock().residents.remove(&account);
            }
            Fate::Travels { to } => depart(hub, server, account, to).await,
            Fate::Dies(_) => bury(hub, server, account, &entry.belongings).await,
        }
    }
}

fn account_of(presence: &Presence, figure: FigureId) -> Option<String> {
    let is_figure = |(_, resident): &(&String, &Resident)| resident.figure == figure;
    let found = presence.residents.iter().find(is_figure);
    found.map(|(account, _)| account.clone())
}

fn remember_body(hub: &Hub, account: &str, entry: FigureEntry) {
    if let Some(resident) = hub.roster.lock().residents.get_mut(account)
        && entry.body.is_some()
    {
        resident.safe_body = entry.body;
    }
}

async fn depart(hub: &Arc<Hub>, server: &Server, account: String, to: &str) {
    let still_connected = {
        let mut presence = hub.roster.lock();
        let is_stored = |resident: &Resident| resident.stored.is_some();
        if presence.residents.get(&account).is_some_and(is_stored) {
            presence.residents.remove(&account);
            false
        } else {
            if let Some(resident) = presence.residents.get_mut(&account) {
                resident.phase = Phase::Travelling;
            }
            true
        }
    };
    if still_connected && let Some(player) = online_player(server, &account) {
        travel::request_connection(&player, to).await;
        travel::turn_back_later(hub, account);
    }
}

async fn bury(hub: &Arc<Hub>, server: &Server, account: String, lost: &Belongings) {
    let resident = hub.roster.lock().residents.remove(&account);
    let Some(player) = online_player(server, &account) else {
        return;
    };
    hub.roster.lock().fallen.insert(account.clone());
    strip(&player).await;
    player.send_system_message(TextComponent::text(&farewell(lost)), false);
    if let Some(Phase::Dying {
        respawned: true, ..
    }) = resident.map(|resident| resident.phase)
    {
        arrival::begin_new_life_later(hub, account);
    }
}

fn farewell(lost: &Belongings) -> String {
    let items = lost.inventory.len() + lost.storage.len() + lost.loose.len();
    format!(
        "Deine Figur ist tot. Verloren: Level {} und {items} Gegenstände. \
         Mit „Wiederbeleben“ beginnst du eine neue Figur.",
        lost.experience.level
    )
}
