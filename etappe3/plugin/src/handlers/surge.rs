use plugin_messages::ToLevel;
use pumpkin_plugin_api::{
    Server,
    events::{EventHandler, EventRef, PlayerInteractEvent},
    events_wit::InteractAction,
};

use super::Handler;
use crate::{
    convert::{age_of_world, player_entity_id},
    level_link,
};

/// Right click while sneaking, at the air, a block or an enemy. The client reports all of them
/// as the use of the held item.
impl EventHandler<PlayerInteractEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEvent>) {
        let Ok(mut click) = event.get() else { return };
        let is_right_click = matches!(
            click.action,
            InteractAction::RightClickAir | InteractAction::RightClickBlock
        );
        let is_sneaking = || {
            self.0
                .fighters
                .with(&click.player, |combatant| combatant.is_sneaking)
        };
        if !is_right_click || !is_sneaking() {
            return;
        }
        let now = age_of_world(&click.player);
        if !self.0.fighters.is_armed(&click.player, now).await {
            return;
        }
        if let Some((area, surge)) = self.0.fighters.surge(&click.player, now) {
            let world = click.player.get_world();
            if self.0.enemies.receive_surge(&world, &area, &surge).await {
                let fighter = player_entity_id(&click.player);
                level_link::tell(ToLevel::Fought { fighter }).await;
            }
        }
        click.cancelled = true;
        let _ = event.set(click);
    }
}
