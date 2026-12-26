use azalea::{BlockPos, Vec3};

/** Places of the two levels, as `etappe4/testserver/config` names them. */
pub const FERRY: Vec3 = Vec3::new(2.5, 65.0, 0.5);
pub const BEFORE_TOWN_GATE: Vec3 = Vec3::new(-142.5, 79.0, 0.5);
pub const TOWN_GATE: BlockPos = BlockPos::new(-146, 79, 0);
pub const ARRIVAL_IN_TOWN: Vec3 = Vec3::new(-143.5, 79.0, 0.5);
pub const LAND_GATE: BlockPos = BlockPos::new(104, 93, 51);
pub const ARRIVAL_IN_LAND: Vec3 = Vec3::new(101.5, 93.0, 51.5);
/** A few steps before the first two silt runners on the path. */
pub const BEFORE_FIRST_ENEMY: Vec3 = Vec3::new(68.5, 0.0, 28.5);
pub const BEFORE_SECOND_ENEMY: Vec3 = Vec3::new(32.5, 0.0, 8.5);
pub const BOSS_ENTRANCE: Vec3 = Vec3::new(-171.5, 67.0, 31.5);
pub const IN_BOSS_ROOM: Vec3 = Vec3::new(-59.5, 21.0, -193.5);
/** Floor and ceiling of the room under the hills. */
pub const BOSS_ROOM: std::ops::Range<f64> = 19.0..30.0;
