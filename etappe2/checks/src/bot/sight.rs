//! What a bot sees: its body, its items and what is around it.

use std::collections::BTreeSet;

use azalea::{
    BlockPos, EntityRef, Vec3,
    core::entity_id::MinecraftEntityId,
    ecs::query::{With, Without},
    entity::{
        Dead, LocalEntity, Position,
        metadata::{AbstractMonster, Item, ItemItem, Mannequin},
    },
    registry::{
        builtin::ItemKind,
        item::{ItemStack, components::CustomName},
    },
};
use eyre::Result;

use super::Bot;
use crate::world::TOKEN_PREFIX;

impl Bot {
    pub fn position(&self) -> Result<Vec3> {
        Ok(self.client()?.position()?)
    }

    /// The level is there once the blocks around the bot are known.
    pub fn sees_ground(&self) -> bool {
        let block = || -> Result<_> {
            let world = self.client()?.world()?;
            let position = BlockPos::from(self.position()?);
            Ok(world.read().get_block_state(position))
        };
        block().is_ok_and(|block| block.is_some())
    }

    pub fn health(&self) -> Result<f32> {
        Ok(self.client()?.health()?)
    }

    pub fn items(&self) -> Result<Vec<ItemStack>> {
        Ok(self.client()?.menu()?.slots())
    }

    pub fn count_of(&self, kind: ItemKind) -> Result<i32> {
        let items = self.items()?;
        let matching = items.iter().filter(|item| item.kind() == kind);
        Ok(matching.map(ItemStack::count).sum())
    }

    /// The names of all unique items this bot carries.
    pub fn tokens(&self) -> Result<BTreeSet<String>> {
        Ok(self.items()?.iter().filter_map(token_name).collect())
    }

    pub fn tokens_on_ground(&self) -> Result<BTreeSet<String>> {
        let items = self.items_on_ground()?;
        let names = items.iter().filter_map(|entity| {
            let item = entity.component::<ItemItem>().ok()?;
            token_name(&item)
        });
        Ok(names.collect())
    }

    pub fn nearest_monster(&self) -> Result<Option<EntityRef>> {
        Ok(self.client()?.nearest_entity_by::<&Position, (
            With<AbstractMonster>,
            Without<LocalEntity>,
            Without<Dead>,
        )>(|_: &Position| true)?)
    }

    pub fn nearest_item(&self) -> Result<Option<Vec3>> {
        let items = self.items_on_ground()?;
        Ok(items.first().map(|item| item.position()).transpose()?)
    }

    fn items_on_ground(&self) -> Result<Vec<EntityRef>> {
        let in_sight = self.diary().in_sight;
        let mut items = self.client()?.nearest_entities::<With<Item>>()?.into_vec();
        items.retain(|item| {
            let id = item.component::<MinecraftEntityId>();
            id.is_ok_and(|id| in_sight.contains(&id))
        });
        Ok(items)
    }

    /// Whether the figure of a disconnected player still stands somewhere in sight.
    pub fn sees_stand_in(&self) -> bool {
        let stand_ins = self
            .client()
            .map(|client| client.nearest_entities::<(With<Mannequin>, Without<Dead>)>());
        matches!(stand_ins, Ok(Ok(found)) if !found.is_empty())
    }
}

fn token_name(item: &ItemStack) -> Option<String> {
    let name = item.get_component::<CustomName>()?.name.to_string();
    name.starts_with(TOKEN_PREFIX).then_some(name)
}
