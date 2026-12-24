use enemy_rules::{area::Point, enemy::Target};
use pumpkin_plugin_api::{
    Player, Server,
    common::{GameMode, Position},
    world::World,
};

pub const fn point((x, y, z): Position) -> Point {
    Point::new(x, y, z)
}

pub const fn position(point: Point) -> Position {
    (point.x, point.y, point.z)
}

/// The index of a target is its place in the returned player list.
pub fn find_targets(server: &Server, world: &World) -> (Vec<Player>, Vec<Target<usize>>) {
    let world_name = world.get_name();
    let players: Vec<Player> = server
        .get_all_players()
        .into_iter()
        .filter(|player| player.get_world().get_name() == world_name && can_be_hurt(player))
        .collect();
    let targets = players
        .iter()
        .enumerate()
        .map(|(id, player)| Target {
            id,
            position: point(player.get_position()),
        })
        .collect();
    (players, targets)
}

fn can_be_hurt(player: &Player) -> bool {
    matches!(
        player.get_gamemode(),
        GameMode::Survival | GameMode::Adventure
    ) && player.get_health() > 0.0
}
