//! Combat rules without Minecraft or Pumpkin. Interfaces S5 and S6 in `etappe3/SCHNITTSTELLEN.md`.

pub mod enemy;
pub mod fighter;
pub mod geometry;
pub mod retreat;

/// Game time in server ticks of 50 ms. The caller always passes the current tick.
pub type Tick = i64;
