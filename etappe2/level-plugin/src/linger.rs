//! A figure whose connection broke during a fight stays in the world for a while.

use std::{collections::HashSet, sync::Arc};

use figures::state::{FigureState, Place};
use plugin_messages::stand_in_tag;
use pumpkin_plugin_api::{
    EntityType, Player, TextComponent,
    world::{Entity, EquipmentSlot, World},
};

use crate::{
    Hub,
    chunks::{chunk_at, chunks_around},
    convert::{effects::restore_effect, restore::restore_item},
    roster::{Phase, Resident},
};

const PROVOKE_TICKS: u64 = 10;
const PROVOKE_RADIUS: f64 = 16.0;
const ARMOR: [(u8, EquipmentSlot); 5] = [
    (36, EquipmentSlot::Feet),
    (37, EquipmentSlot::Legs),
    (38, EquipmentSlot::Chest),
    (39, EquipmentSlot::Head),
    (40, EquipmentSlot::OffHand),
];

/// Puts a stand-in where the player was. It only carries copies, which never drop.
pub async fn replace_player(hub: &Hub, player: &Player, account: &str) {
    let Some((name, state)) = stored_state(hub, account) else {
        return;
    };
    let world = player.get_world();
    let (x, _, z) = player.get_position();
    // Once the player is gone, Pumpkin clears the chunks nobody else is near to, with the stand-in.
    hub.linger_chunks
        .hold_too(&world, chunks_around(chunk_at(x, z)));
    let stand_in = world
        .spawn_entity(EntityType::Mannequin, player.get_position())
        .await;
    stand_in.set_rotation(player.get_yaw(), player.get_pitch());
    stand_in.set_custom_name(TextComponent::text(&name));
    stand_in.set_custom_name_visible(true);
    stand_in.add_scoreboard_tag(&stand_in_tag(account));
    dress(&stand_in, &state).await;
    let id = stand_in.get_id().cast_signed();
    if let Some(Resident {
        phase: Phase::Lingering { stand_in: slot, .. },
        ..
    }) = hub.roster.lock().residents.get_mut(account)
    {
        *slot = Some(id);
        return;
    }
    stand_in.remove();
}

/// Copies wounds and movements into the figures and ends the waiting when the time is up.
pub fn watch(hub: &Arc<Hub>, world: &World) {
    let now = hub.clock.now();
    let mut chunks = HashSet::new();
    let mut expired = false;
    let mut presence = hub.roster.lock();
    for resident in presence.residents.values_mut() {
        let Phase::Lingering { until, stand_in } = resident.phase else {
            continue;
        };
        let entity = stand_in.and_then(|id| world.get_entity_by_id(id));
        if let (Some(entity), Some(state)) = (&entity, &mut resident.stored) {
            copy_body(entity, state);
            if now.is_multiple_of(PROVOKE_TICKS) {
                provoke(world, entity);
            }
        }
        if let Some(Place::At { x, z, .. }) =
            resident.stored.as_ref().map(|state| &state.body.place)
        {
            chunks.extend(chunks_around(chunk_at(*x, *z)));
        }
        if now >= until {
            if let Some(entity) = entity {
                entity.remove();
            }
            resident.phase = Phase::Leaving;
            expired = true;
        }
    }
    drop(presence);
    hub.linger_chunks.hold_exactly(world, &chunks);
    if expired {
        hub.saving.request();
    }
}

fn stored_state(hub: &Hub, account: &str) -> Option<(String, FigureState)> {
    let presence = hub.roster.lock();
    let resident = presence.residents.get(account)?;
    Some((resident.name.clone(), resident.stored.clone()?))
}

async fn dress(stand_in: &Entity, state: &FigureState) {
    let Some(living) = stand_in.as_living() else {
        return;
    };
    let vitals = &state.body.vitals;
    living.set_max_health(vitals.max_health);
    living.set_health(vitals.health);
    living.set_absorption(vitals.absorption);
    let main_hand = (state.belongings.selected_slot, EquipmentSlot::MainHand);
    for (slot, equipment) in ARMOR.into_iter().chain([main_hand]) {
        let mut items = state.belongings.inventory.iter();
        if let Some(entry) = items.find(|entry| entry.slot == slot) {
            living
                .set_equipment(equipment, restore_item(&entry.item))
                .await;
        }
    }
    for effect in state.body.effects.iter().filter_map(restore_effect) {
        living.add_effect(effect).await;
    }
}

fn copy_body(entity: &Entity, state: &mut FigureState) {
    if let Some(living) = entity.as_living() {
        state.body.vitals.health = living.get_health();
        state.body.vitals.absorption = living.get_absorption();
    }
    let (x, y, z) = entity.get_position();
    state.body.place = Place::At {
        x,
        y,
        z,
        yaw: entity.get_yaw(),
        pitch: entity.get_pitch(),
    };
}

/// Mobs forget a player that vanishes, so those nearby get the stand-in as their target.
fn provoke(world: &World, stand_in: &Entity) {
    let id = stand_in.get_id().cast_signed();
    let (x, y, z) = stand_in.get_position();
    let radius = PROVOKE_RADIUS;
    let nearby = world.get_entities_in_box(
        (x - radius, y - radius, z - radius),
        (x + radius, y + radius, z + radius),
    );
    for mob in nearby.iter().filter_map(Entity::as_mob) {
        if mob.get_target().is_none() {
            mob.set_target(world.get_entity_by_id(id));
        }
    }
}
