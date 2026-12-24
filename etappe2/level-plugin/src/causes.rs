//! Tells players in their own language why a figure died.

const UNKNOWN: &str = "aus ungeklärter Ursache gestorben";
const CAUSES: [(&str, &str); 16] = [
    ("fall", "aus zu großer Höhe gestürzt"),
    ("drown", "ertrunken"),
    ("lava", "in Lava verbrannt"),
    ("infire", "im Feuer verbrannt"),
    ("onfire", "verbrannt"),
    ("starve", "verhungert"),
    ("inwall", "erstickt"),
    ("cactus", "an einem Kaktus gestorben"),
    ("freeze", "erfroren"),
    ("outofworld", "aus der Welt gefallen"),
    ("lightningbolt", "vom Blitz getroffen"),
    ("wither", "am Wither-Effekt gestorben"),
    ("magic", "durch Magie gestorben"),
    ("indirectmagic", "durch Magie gestorben"),
    ("explosion", "durch eine Explosion gestorben"),
    ("genericKill", "von der Spielleitung entfernt"),
];

pub fn describe(kind: &str, killer: Option<&str>) -> String {
    if let Some(killer) = killer {
        return format!("getötet von {killer}");
    }
    let kind = letters(kind);
    let known = CAUSES.iter().find(|(name, _)| letters(name) == kind);
    known.map_or(UNKNOWN, |(_, text)| text).to_owned()
}

/// The game writes the same kind of damage in several ways, such as `IN_WALL` and `InWall`.
fn letters(name: &str) -> String {
    let name = name.rsplit([':', ' ']).next().unwrap_or(name);
    name.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}
