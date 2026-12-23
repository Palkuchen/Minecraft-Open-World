use std::sync::Arc;

use handover::protocol::Request;
use pumpkin_plugin_api::Server;

use super::figure_id;
use crate::{
    Gate,
    capture::{capture, current_place},
};

pub async fn save_active_figures(gate: Arc<Gate>, server: Server) {
    for player in server.get_all_players() {
        let figure = figure_id(&player);
        if !gate.figures.is_active(&figure) {
            continue;
        }
        let place = current_place(&player, &gate.level.name);
        let result = match capture(&player, place).await {
            Ok(snapshot) => gate.client.expect_done(&Request::Save {
                figure: figure.clone(),
                level: gate.level.name.clone(),
                snapshot,
            }),
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            tracing::warn!("figure {figure} not autosaved: {error}");
        }
    }
}
