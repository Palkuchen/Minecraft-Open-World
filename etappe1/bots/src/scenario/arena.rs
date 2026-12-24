use std::time::Duration;

use azalea::Vec3;
use eyre::Result;
use tokio::time::sleep;

use crate::server::TestServer;

pub const FLOOR_Y: i32 = 200;
const WALL_HEIGHT: i32 = 4;
const CHUNK_LOAD_TIME: Duration = Duration::from_secs(3);

/** A walled stone platform high above the generated terrain, centred on x = z = 0. */
pub struct Arena {
    half_size: i32,
}

impl Arena {
    pub async fn build(server: &mut TestServer, half_size: i32) -> Result<Self> {
        let (near, far) = (-half_size, half_size);
        let (floor, top) = (FLOOR_Y, FLOOR_Y + WALL_HEIGHT);
        server.command(&format!("forceload add {near} {near} {far} {far}"))?;
        sleep(CHUNK_LOAD_TIME).await;
        let commands = [
            format!("fill {near} {floor} {near} {far} {floor} {far} minecraft:stone"),
            format!("fill {near} {floor} {near} {far} {top} {near} minecraft:stone"),
            format!("fill {near} {floor} {far} {far} {top} {far} minecraft:stone"),
            format!("fill {near} {floor} {near} {near} {top} {far} minecraft:stone"),
            format!("fill {far} {floor} {near} {far} {top} {far} minecraft:stone"),
            "gamerule spawn_mobs false".to_owned(),
            "gamerule keep_inventory true".to_owned(),
            "gamerule immediate_respawn true".to_owned(),
            format!("setworldspawn 0 {} 0", floor + 1),
        ];
        for command in commands {
            server.command(&command)?;
        }
        sleep(CHUNK_LOAD_TIME).await;
        Ok(Self { half_size })
    }

    /** Spreads points evenly over the platform, away from the walls. */
    pub fn point(&self, index: usize, total: usize) -> Vec3 {
        let columns = (total as f64).sqrt().ceil() as usize;
        let span = f64::from(self.half_size - 2) * 2.0;
        let cell = |i: usize| (i as f64 + 0.5) / columns as f64 * span - span / 2.0;
        Vec3::new(
            cell(index % columns),
            f64::from(FLOOR_Y + 1),
            cell(index / columns),
        )
    }
}
