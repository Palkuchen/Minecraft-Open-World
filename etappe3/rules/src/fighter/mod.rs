//! What a player can do and what happens to them.

mod catalog;
mod dash;
mod stamina;
mod state;
mod weapon;

pub use catalog::{FIRST_FIGHTER, KEEL_BLADE};
pub use dash::{Dash, MoveKeys};
pub use stamina::{Stamina, StaminaProfile};
pub use state::{Defence, Dodge, Fighter, FighterProfile, Status, Strike};
pub use weapon::{ComboStep, Weapon};
