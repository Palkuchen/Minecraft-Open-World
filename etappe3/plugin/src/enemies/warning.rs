use combat_rules::{
    Tick,
    geometry::{Area, Direction, Point},
};
use pumpkin_plugin_api::{
    DisplayEntity, DisplayTransformation, EntityDisplayExt, EntityType, Quaternionf, Vector3f,
    world::{World, resolve_block_state},
};

use crate::convert::{entity_id, position};

const WARNING_TAG: &str = "enemy_warning";
const BORDER_BLOCK: &str = "minecraft:red_concrete";
const TIMER_BLOCK: &str = "minecraft:orange_concrete";
const THICKNESS: f64 = 0.15;
const TIMER_THICKNESS: f64 = 0.1;
const FLATNESS: f64 = 0.5;
const HEIGHT_ABOVE_FLOOR: f64 = 0.02;
const START_SIZE: f64 = 0.02;
/// Until then every client has drawn the start size and grows from there, not from a full block.
const GROWS_AFTER: Tick = 5;
/// Block light and sky light 15, as the client packs them.
const FULL_BRIGHTNESS: i32 = (15 << 4) | (15 << 20);

/// The border of an area and a second border that grows from its origin until the strike.
pub struct Warning {
    parts: Vec<i32>,
    growing: Vec<(i32, DisplayTransformation)>,
    duration: Tick,
    age: Tick,
}

impl Warning {
    pub async fn draw(world: &World, area: &Area, duration: Tick) -> Self {
        let mut warning = Self {
            parts: Vec::new(),
            growing: Vec::new(),
            duration,
            age: 0,
        };
        for bar in bars(area) {
            let border = bar.lying(bar.center, THICKNESS, 1.0);
            if let Some(id) = spawn(world, BORDER_BLOCK, bar.center, border).await {
                warning.parts.push(id);
            }
            let start = bar.lying(area.origin, TIMER_THICKNESS, START_SIZE);
            if let Some(id) = spawn(world, TIMER_BLOCK, area.origin, start).await {
                warning.parts.push(id);
                let end = bar.lying(area.origin, TIMER_THICKNESS, 1.0);
                warning.growing.push((id, end));
            }
        }
        warning
    }

    pub fn tick(&mut self, world: &World) {
        self.age += 1;
        if self.age == GROWS_AFTER {
            self.grow(world);
        }
    }

    fn grow(&mut self, world: &World) {
        let duration = i32::try_from(self.duration - self.age).unwrap_or_default();
        for (id, end) in self.growing.drain(..) {
            let Some(entity) = world.get_entity_by_id(id) else {
                continue;
            };
            let Some(display) = DisplayEntity::from_entity(&entity) else {
                continue;
            };
            display.set_interpolation_duration(duration);
            display.set_interpolation_start(0);
            display.set_transformation(end);
        }
    }

    pub fn erase(self, world: &World) {
        for id in self.parts {
            if let Some(entity) = world.get_entity_by_id(id) {
                entity.remove();
            }
        }
    }

    pub fn contains_part(&self, id: i32) -> bool {
        self.parts.contains(&id)
    }
}

/// A crash in the middle of an attack leaves its warning in the saved world.
pub fn remove_leftovers(world: &World, is_known: impl Fn(i32) -> bool) {
    for entity in world.get_entities() {
        if entity.has_scoreboard_tag(WARNING_TAG) && !is_known(entity_id(&entity)) {
            entity.remove();
        }
    }
}

struct Bar {
    center: Point,
    along: Direction,
    length: f64,
}

fn bars(area: &Area) -> Vec<Bar> {
    let corners = area.outline();
    let next = corners.iter().cycle().skip(1);
    corners
        .iter()
        .zip(next)
        .filter_map(|(from, to)| {
            let along = Direction::between(*from, *to)?;
            let length = from.horizontal_distance(*to);
            Some(Bar {
                center: from.moved(along, length / 2.0),
                along,
                length,
            })
        })
        .collect()
}

impl Bar {
    /// Stretches a block into this bar, seen from an entity at `base`. A size below one shrinks
    /// the bar towards the base.
    fn lying(&self, base: Point, thickness: f64, size: f64) -> DisplayTransformation {
        let (length, thickness) = (self.length * size, thickness * size);
        let angle = (-self.along.z).atan2(self.along.x);
        let (sin, cos) = angle.sin_cos();
        let (half_length, half_thickness) = (length / 2.0, thickness / 2.0);
        DisplayTransformation {
            translation: vector(
                (self.center.x - base.x) * size - (half_length * cos + half_thickness * sin),
                0.0,
                (self.center.z - base.z) * size + half_length * sin - half_thickness * cos,
            ),
            scale: vector(length, thickness * FLATNESS, thickness),
            left_rotation: rotation_around_y(angle),
            right_rotation: rotation_around_y(0.0),
        }
    }
}

async fn spawn(
    world: &World,
    block: &str,
    place: Point,
    shape: DisplayTransformation,
) -> Option<i32> {
    let block_state = resolve_block_state(block, &[])?;
    let above_floor = Point::new(place.x, place.y + HEIGHT_ABOVE_FLOOR, place.z);
    let entity = world
        .spawn_entity(EntityType::BlockDisplay, position(above_floor))
        .await;
    entity.add_scoreboard_tag(WARNING_TAG);
    let shown = entity.as_block_display()?;
    shown.set_block_state_id(block_state);
    let display = shown.get_display();
    display.set_transformation(shape);
    display.set_brightness(FULL_BRIGHTNESS);
    Some(entity_id(&entity))
}

const fn vector(x: f64, y: f64, z: f64) -> Vector3f {
    Vector3f {
        x: x as f32,
        y: y as f32,
        z: z as f32,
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
