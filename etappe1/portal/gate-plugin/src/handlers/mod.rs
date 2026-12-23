pub mod arrival;
pub mod autosave;
pub mod departure;
pub mod gate;
pub mod login;
pub mod packet_guard;
pub mod pickup_guard;

use pumpkin_plugin_api::{Player, uuid};

pub fn figure_id(player: &Player) -> String {
    uuid::to_string(player.get_id())
}
