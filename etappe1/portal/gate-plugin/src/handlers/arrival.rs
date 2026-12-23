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
            None => kit::equip(&join.player).await,
        }
        self.0.figures.set(&figure, FigureState::Active);
    }
}

impl ArrivalHandler {
    async fn settle(&self, player: &Player, snapshot: &Snapshot) -> Result<(), String> {
        let items = prepare_items(snapshot)?;
        let spot = self.0.level.spot(&snapshot.place);
        player
            .teleport(
                spot.position,
                Some(spot.yaw),
                Some(spot.pitch),
                player.get_world(),
            )
            .await;
        restore(player, snapshot, items).await;
        Ok(())
    }
}
