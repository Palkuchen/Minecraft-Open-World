//! What the level plugin and the combat plugin tell each other. Each of them also works alone.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const LEVEL_PLUGIN: &str = "level-plugin";
pub const COMBAT_PLUGIN: &str = "combat-plugin";

/// The body that stays behind when a connection breaks during a fight carries this tag, followed
/// by the account of its player. Enemies treat it like the player.
const STAND_IN_TAG: &str = "stand_in.";

/// From the combat plugin to the level plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToLevel {
    /// The next damage this entity takes comes from an enemy. The server itself does not know that.
    Attacked { victim: i32, enemy: String },
    /// A player reached an enemy without the server knowing who it was.
    Fought { fighter: i32 },
}

/// From the level plugin to the combat plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToCombat {
    /// A new figure needs its weapons.
    Arm { account: String },
}

#[must_use]
pub fn encode(message: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(message).expect("messages have only text keys")
}

/// # Errors
///
/// If the bytes are not a message of this kind.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(|error| error.to_string())
}

#[must_use]
pub fn stand_in_tag(account: &str) -> String {
    format!("{STAND_IN_TAG}{account}")
}

/// The account whose stand-in carries these tags.
#[must_use]
pub fn stand_in_account(tags: &[String]) -> Option<&str> {
    tags.iter().find_map(|tag| tag.strip_prefix(STAND_IN_TAG))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_arrives_unchanged() {
        let attacked = ToLevel::Attacked {
            victim: 7,
            enemy: "Schlickläufer".to_owned(),
        };
        assert_eq!(decode(&encode(&attacked)), Ok(attacked));
    }

    #[test]
    fn a_message_for_the_other_side_is_refused() {
        let fought = encode(&ToLevel::Fought { fighter: 7 });
        assert!(decode::<ToCombat>(&fought).is_err());
    }

    #[test]
    fn only_stand_ins_have_an_account() {
        let tags = ["enemy.testboss".to_owned(), stand_in_tag("some-account")];
        assert_eq!(stand_in_account(&tags), Some("some-account"));
        assert_eq!(stand_in_account(&tags[..1]), None);
    }
}
