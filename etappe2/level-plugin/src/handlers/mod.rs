pub mod combat;
pub mod death;
pub mod items;
pub mod locked_world;
pub mod peace;
pub mod presence;
pub mod social;
pub mod tick;

use pumpkin_plugin_api::{Player, uuid};

/// Accounts are written the same way everywhere, also in the database.
pub fn account_of(player: &Player) -> String {
    uuid::to_string(player.get_id())
}
