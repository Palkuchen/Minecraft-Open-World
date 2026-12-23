use std::sync::Arc;

use handover::snapshot::Snapshot;
use pumpkin_plugin_api::{
    Player, Server,
    events::{EventHandler, EventRef, PlayerJoinEvent},
};

use super::figure_id;
use crate::{
    Gate,
    figures::FigureState,
    kit,
    level::{Level, Spot},
    restore::{prepare_items, restore},
};

pub struct ArrivalHandler(pub Arc<Gate>);

impl EventHandler<PlayerJoinEvent> for ArrivalHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else { return };
        let figure = figure_id(&join.player);
        let Some(snapshot) = self.0.figures.take_arrival(&figure) else {
            return;
        };
        match snapshot {
            Some(snapshot) => {
                if let Err(error) = self.settle(&join.player, &snapshot).await {
                    tracing::error!("figure {figure} not restored and not saved: {error}");
                    return;
                }
            }
            None => {
                place(&join.player, &Level::start_spot()).await;
                kit::equip(&join.player).await;
            }
        }
        self.0.figures.set(&figure, FigureState::Active);
    }
}

impl ArrivalHandler {
    async fn settle(&self, player: &Player, snapshot: &Snapshot) -> Result<(), String> {
        let items = prepare_items(snapshot)?;
        place(player, &self.0.level.spot(&snapshot.place)).await;
        restore(player, snapshot, items).await;
        Ok(())
    }
}

async fn place(player: &Player, spot: &Spot) {
    player
        .teleport(
            spot.position,
            Some(spot.yaw),
            Some(spot.pitch),
            player.get_world(),
        )
        .await;
}
