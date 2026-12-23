use azalea::{
    InGameState,
    app::{App, Plugin},
    ecs::{
        entity::Entity,
        event::EntityEvent,
        lifecycle::Remove,
        observer::On,
        query::With,
        system::{Commands, Query},
    },
    entity::{HasClientLoaded, InLoadedChunk, metadata::Item},
};

/// The normal client starts every level from scratch and reports once it has loaded.
/// Azalea 0.17.0 carries both the report and the old entities over to the next level.
pub struct FreshLevelPlugin;

impl Plugin for FreshLevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(forget_level);
    }
}

fn forget_level(
    left: On<Remove<InGameState>>,
    items: Query<Entity, With<Item>>,
    mut commands: Commands,
) {
    if let Ok(mut bot) = commands.get_entity(left.event_target()) {
        bot.try_remove::<(HasClientLoaded, InLoadedChunk)>();
    }
    for item in items {
        commands.entity(item).try_despawn();
    }
}
