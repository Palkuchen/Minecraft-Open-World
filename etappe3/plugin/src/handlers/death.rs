use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerDeathEvent},
};

use super::Handler;

/// Damage of a plugin has no attacker, so Pumpkin cannot name the enemy in its message. The level
/// plugin does that itself, and Pumpkin calls both of them in no fixed order.
impl EventHandler<PlayerDeathEvent> for Handler {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(mut death) = event.get() else { return };
        let enemy = self.0.fighters.with(&death.player, |combatant| {
            let enemy = combatant.hit_by.clone();
            enemy.filter(|_| !combatant.is_death_explained)
        });
        let Some(enemy) = enemy else { return };
        let message = format!("{enemy} hat {} besiegt", death.player.get_name());
        death.death_message = TextComponent::text(&message);
        let _ = event.set(death);
    }
}
