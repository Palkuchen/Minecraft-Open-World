//! What an enemy or boss does. Its values come from a file, see `description`.

mod description;
mod group;
mod mind;
mod senses;

pub use description::{
    Aim, Attack, Description, DescriptionError, GroupScaling, Marks, Phase, Prowl,
};
pub use group::Group;
pub use mind::{Action, Enemy};
pub use senses::{Senses, Target};
