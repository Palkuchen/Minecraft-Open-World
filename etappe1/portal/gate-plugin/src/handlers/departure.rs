use std::sync::Arc;

use handover::{protocol::Request, snapshot::Snapshot};
use pumpkin_plugin_api::{
    Player, Server,
    events::{EventHandler, EventRef, PlayerLeaveEvent},
};

use super::figure_id;
use crate::{
    Gate,
    capture::{capture, current_place},
    figures::FigureState,
};

pub struct DepartureHandler(pub Arc<Gate>);

impl EventHandler<PlayerLeaveEvent> for DepartureHandler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(leave) = event.get() else { return };
        let figure = figure_id(&leave.player);
        let snapshot = match self.0.figures.remove(&figure) {
            Some(FigureState::Active) => self.last_snapshot(&leave.player, &figure).await,
            Some(FigureState::Arriving(_)) => None,
            Some(FigureState::InTransit { .. }) | None => return,
        };
        let request = Request::Leave {
            figure: figure.clone(),
            level: self.0.level.name.clone(),
            snapshot,
        };
        if let Err(error) = self.0.client.expect_done(&request) {
            tracing::error!("figure {figure} not saved: {error}");
        }
    }
}

impl DepartureHandler {
    async fn last_snapshot(&self, player: &Player, figure: &str) -> Option<Box<Snapshot>> {
        player.close_inventory().await;
        let place = current_place(player, &self.0.level.name);
        capture(player, place)
            .await
            .inspect_err(|error| tracing::error!("figure {figure} not captured: {error}"))
            .ok()
    }
}
