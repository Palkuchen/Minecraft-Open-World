use std::f64::consts::{FRAC_PI_2, TAU};

use enemy_rules::area::{Area, Point};
use pumpkin_plugin_api::{
    DisplayTransformation, EntityDisplayExt, EntityType, Quaternionf, Vector3f,
    world::{World, resolve_block_state},
};

use crate::{adoption::entity_id, arena::position};

pub const WARNING_TAG: &str = "test_enemy_warning";
const SEGMENTS: u32 = 16;
const SEGMENT_THICKNESS: f64 = 0.15;
const HEIGHT_ABOVE_FLOOR: f64 = 0.02;
const WARNING_BLOCK: &str = "minecraft:red_concrete";
/// Block light and sky light 15, as the client packs them.
const FULL_BRIGHTNESS: i32 = (15 << 4) | (15 << 20);

/// Draws the edge of the area on the floor and returns the ids of its parts.
pub async fn draw(world: &World, area: &Area) -> Vec<i32> {
    let Some(block_state) = resolve_block_state(WARNING_BLOCK, &[]) else {
        tracing::error!("{WARNING_BLOCK} is unknown");
        return Vec::new();
    };
    let mut parts = Vec::new();
    for index in 0..SEGMENTS {
        let angle = TAU * f64::from(index) / f64::from(SEGMENTS);
        let entity = world
            .spawn_entity(EntityType::BlockDisplay, position(edge_point(area, angle)))
            .await;
        entity.add_scoreboard_tag(WARNING_TAG);
        parts.push(entity_id(&entity));
        let Some(block) = entity.as_block_display() else {
            continue;
        };
        block.set_block_state_id(block_state);
        let display = block.get_display();
        display.set_transformation(along_edge(area.radius, angle));
        display.set_brightness(FULL_BRIGHTNESS);
    }
    parts
}

pub fn erase(world: &World, parts: &[i32]) {
    for id in parts {
        if let Some(entity) = world.get_entity_by_id(*id) {
            entity.remove();
        }
    }
}

fn edge_point(area: &Area, angle: f64) -> Point {
    Point::new(
        area.center.x + area.radius * angle.cos(),
        area.center.y + HEIGHT_ABOVE_FLOOR,
        area.center.z + area.radius * angle.sin(),
    )
}

/// Turns a block into a flat bar that is centred on its position and follows the circle.
fn along_edge(radius: f64, angle: f64) -> DisplayTransformation {
    let length = TAU * radius / f64::from(SEGMENTS);
    let turn = -(angle + FRAC_PI_2);
    let (sin, cos) = turn.sin_cos();
    let (half_length, half_thickness) = (length / 2.0, SEGMENT_THICKNESS / 2.0);
    let vector = |x: f64, y: f64, z: f64| Vector3f {
        x: x as f32,
        y: y as f32,
        z: z as f32,
    };
    DisplayTransformation {
        translation: vector(
            -(half_length * cos + half_thickness * sin),
            0.0,
            half_length * sin - half_thickness * cos,
        ),
        scale: vector(length, SEGMENT_THICKNESS / 2.0, SEGMENT_THICKNESS),
        left_rotation: rotation_around_y(turn),
        right_rotation: rotation_around_y(0.0),
    }
}

fn rotation_around_y(angle: f64) -> Quaternionf {
    let (sin, cos) = (angle / 2.0).sin_cos();
    Quaternionf {
        x: 0.0,
        y: sin as f32,
        z: 0.0,
        w: cos as f32,
    }
}
