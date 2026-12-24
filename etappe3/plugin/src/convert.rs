use combat_rules::geometry::Point;
use pumpkin_plugin_api::{
    Player,
    common::{GameMode, Position},
    uuid,
    world::Entity,
};

pub const fn point((x, y, z): Position) -> Point {
    Point::new(x, y, z)
}

pub const fn position(point: Point) -> Position {
    (point.x, point.y, point.z)
}

pub fn entity_id(entity: &Entity) -> i32 {
    entity.get_id().cast_signed()
}

pub fn player_entity_id(player: &Player) -> i32 {
    entity_id(&player.as_entity())
}

pub fn can_be_hurt(player: &Player) -> bool {
    matches!(
        player.get_gamemode(),
        GameMode::Survival | GameMode::Adventure
    ) && player.get_health() > 0.0
}

pub fn player_key(player: &Player) -> String {
    uuid::to_string(player.get_id())
}

pub fn age_of_world(player: &Player) -> i64 {
    player.get_world().get_world_age()
}
