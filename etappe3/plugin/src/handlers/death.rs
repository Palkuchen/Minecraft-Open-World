use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerDeathEvent},
};

use super::Handler;

/// Damage of a plugin has no attacker, so Pumpkin cannot name the enemy in its message.
impl EventHandler<PlayerDeathEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(mut death) = event.get() else { return };
        let enemy = self
            .0
            .fighters
            .with(&death.player, |combatant| combatant.hit_by.clone());
        let Some(enemy) = enemy else { return };
        let message = format!("{enemy} hat {} besiegt", death.player.get_name());
        death.death_message = TextComponent::text(&message);
        let _ = event.set(death);
    }
}
