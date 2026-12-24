use crate::{
    blocks::{lantern, log, stairs},
    hull::{Axis, Hull},
    volume::Volume,
};

const WALL_HEIGHT: i32 = 4;
const ROOF_OVERHANG: i32 = 2;

struct Style {
    frame: &'static str,
    wall: &'static str,
    planks: &'static str,
    slabs: &'static str,
    keel: &'static str,
}

const STYLES: [Style; 4] = [
    Style {
        frame: "stripped_spruce_log",
        wall: "white_terracotta",
        planks: "spruce_planks",
        slabs: "spruce_slab",
        keel: "stripped_oak_log",
    },
    Style {
        frame: "stripped_dark_oak_log",
        wall: "smooth_sandstone",
        planks: "dark_oak_planks",
        slabs: "dark_oak_slab",
        keel: "stripped_spruce_log",
    },
    Style {
        frame: "spruce_log",
        wall: "calcite",
        planks: "acacia_planks",
        slabs: "acacia_slab",
        keel: "stripped_dark_oak_log",
    },
    Style {
        frame: "stripped_oak_log",
        wall: "yellow_terracotta",
        planks: "spruce_planks",
        slabs: "spruce_slab",
        keel: "dark_oak_log",
    },
];

/// A small house under an upturned hull. The door looks east, down to the harbour.
pub struct House {
    pub west: i32,
    pub east: i32,
    pub north: i32,
    pub south: i32,
    pub ground: i32,
    pub style: usize,
}

impl House {
    pub fn build(&self, volume: &mut Volume) {
        let style = &STYLES[self.style % STYLES.len()];
        let top = self.ground + WALL_HEIGHT;
        volume.fill(
            (self.west, self.ground, self.north),
            (self.east, self.ground, self.south),
            "cobblestone",
        );
        volume.fill(
            (self.west, self.ground + 1, self.north),
            (self.east, top + 6, self.south),
            "air",
        );
        self.hull(style).upside_down(volume);
        self.build_walls(volume, style);
        self.build_front(volume);
        self.furnish(volume);
    }

    fn middle(&self) -> (i32, i32) {
        (
            i32::midpoint(self.west, self.east),
            i32::midpoint(self.north, self.south),
        )
    }

    fn hull(&self, style: &Style) -> Hull {
        let across_slope = !self.style.is_multiple_of(3);
        let (deep, wide) = ((self.east - self.west) / 2, (self.south - self.north) / 2);
        let (axis, long, short) = if across_slope {
            (Axis::Z, wide, deep)
        } else {
            (Axis::X, deep, wide)
        };
        Hull {
            center: self.middle(),
            base: self.ground + WALL_HEIGHT,
            half_length: long + ROOF_OVERHANG,
            half_width: f64::from(short) + 1.4,
            height: f64::from(short) + 0.9,
            axis,
            planks: style.planks,
            slabs: style.slabs,
            keel: style.keel,
        }
    }

    fn build_walls(&self, volume: &mut Volume, style: &Style) {
        for x in self.west..=self.east {
            for z in self.north..=self.south {
                let on_x = x == self.west || x == self.east;
                let on_z = z == self.north || z == self.south;
                if !on_x && !on_z {
                    continue;
                }
                for y in self.ground + 1..self.ground + WALL_HEIGHT * 3 {
                    if !volume.is_air(x, y, z) {
                        break;
                    }
                    let block = match y - self.ground {
                        _ if on_x && on_z => log(style.frame, "y"),
                        1 => "stone_bricks".to_owned(),
                        2 if on_x && (z - self.north) % 2 == 0 => "glass_pane".to_owned(),
                        2 if on_z && (x - self.west) % 3 == 0 => "glass_pane".to_owned(),
                        _ => style.wall.to_owned(),
                    };
                    volume.set(x, y, z, &block);
                }
            }
        }
    }

    fn build_front(&self, volume: &mut Volume) {
        let (_, door) = self.middle();
        for (half, y) in [("lower", self.ground + 1), ("upper", self.ground + 2)] {
            let state =
                format!("spruce_door[facing=west,half={half},hinge=left,open=false,powered=false]");
            volume.set(self.east, y, door, &state);
        }
        volume.set(self.east, self.ground + 3, door, "spruce_planks");
        for side in [-2, 2] {
            volume.set(
                self.east + 1,
                self.ground + 1,
                door + side,
                "flowering_azalea",
            );
        }
        volume.set(self.east + 1, self.ground + 3, door, "spruce_fence");
        volume.set(
            self.east + 1,
            self.ground + 2,
            door + 1,
            "wall_torch[facing=east]",
        );
    }

    fn furnish(&self, volume: &mut Volume) {
        let (x, z) = self.middle();
        volume.set(x, self.ground + 1, z, "crafting_table");
        volume.set(x, self.ground + 2, z, &lantern(false));
        volume.set(self.west + 1, self.ground + 1, self.north + 1, "bookshelf");
        volume.set(
            self.west + 1,
            self.ground + 1,
            self.south - 1,
            &stairs("spruce_stairs", "west"),
        );
        volume.set(
            self.west + 1,
            self.ground + 2,
            self.north + 1,
            &lantern(false),
        );
        volume.set(
            self.east - 1,
            self.ground + 1,
            self.south - 1,
            "barrel[facing=up,open=false]",
        );
        volume.set(
            self.east - 1,
            self.ground + 2,
            self.south - 1,
            &lantern(false),
        );
    }
}
