use combat_rules::{Tick, fighter::Status};
use pumpkin_plugin_api::{Player, TextComponent, text::NamedColor};

use super::combatant::Combatant;

/// Parts of a bar, both drawn in full size by the font of the client.
pub const FULL_PART: char = '█';
pub const EMPTY_PART: char = '░';
const STAMINA_PARTS: usize = 10;
/// The client fades the line out after a while without an update.
const REPEAT_INTERVAL: Tick = 20;

pub fn refresh(player: &Player, combatant: &mut Combatant, now: Tick) {
    let status = combatant.fighter.status(now);
    let text = combatant
        .retreat
        .map_or_else(|| line(&status), retreat_line);
    let is_current = combatant
        .shown
        .as_ref()
        .is_some_and(|(shown, at)| *shown == text && now - at < REPEAT_INTERVAL);
    if is_current {
        return;
    }
    let color = if combatant.retreat.is_some() {
        NamedColor::Green
    } else if status.has_opening {
        NamedColor::Gold
    } else if status.can_dodge {
        NamedColor::Aqua
    } else {
        NamedColor::Gray
    };
    player.show_actionbar(TextComponent::text(&text).color_named(color));
    combatant.shown = Some((text, now));
}

fn retreat_line(progress: f64) -> String {
    let filled = (progress * STAMINA_PARTS as f64).floor() as usize;
    format!(
        "Rückzug {}",
        bar(FULL_PART, EMPTY_PART, filled, STAMINA_PARTS)
    )
}

fn line(status: &Status) -> String {
    let filled = (status.stamina * STAMINA_PARTS as f64).floor() as usize;
    let stamina = bar(FULL_PART, EMPTY_PART, filled, STAMINA_PARTS);
    let combo = bar('◆', '◇', status.combo, status.combo_length);
    let opening = if status.has_opening { "   KONTER" } else { "" };
    format!("Ausdauer {stamina}   Kombo {combo}{opening}")
}

pub fn bar(full: char, empty: char, filled: usize, length: usize) -> String {
    (0..length)
        .map(|index| if index < filled { full } else { empty })
        .collect()
}
