use combat_rules::fighter::Weapon;
use pumpkin_plugin_api::{TextComponent, text::NamedColor};

const TEXT: NamedColor = NamedColor::White;
const LABEL: NamedColor = NamedColor::Gray;
const VALUE: NamedColor = NamedColor::Yellow;
const KEY: NamedColor = NamedColor::Aqua;
const TICKS_PER_SECOND: f64 = 20.0;

pub fn name(weapon: &Weapon) -> TextComponent {
    line(&[(&weapon.name, NamedColor::Gold)])
}

/// Every line sets its color, because the client shows lore in dark purple otherwise.
pub fn description(weapon: &Weapon) -> Vec<TextComponent> {
    let combo: Vec<String> = weapon
        .steps
        .iter()
        .map(|step| step.damage.to_string())
        .collect();
    let recovery = weapon.recovery as f64 / TICKS_PER_SECOND;
    vec![
        line(&[(&weapon.hint, TEXT)]),
        line(&[]),
        value("Schaden", &combo.join(" - ")),
        value("Zeit pro Schlag", &format!("{} s", german(recovery))),
        value("Reichweite", &format!("{} Blöcke", german(weapon.reach))),
        value("Abstoß kostet", &format!("{} Ausdauer", weapon.dodge_cost)),
        line(&[]),
        line(&[("F", KEY), (" Abstoß in Laufrichtung", TEXT)]),
        line(&[("Ducken + Rechtsklick", KEY), (" Brandung", TEXT)]),
        line(&[("Knapp ausgewichen: ", LABEL), ("Konter", KEY)]),
    ]
}

fn value(label: &str, value: &str) -> TextComponent {
    line(&[(&format!("{label}: "), LABEL), (value, VALUE)])
}

fn line(parts: &[(&str, NamedColor)]) -> TextComponent {
    let line = TextComponent::text("").italic(false);
    parts.iter().fold(line, |line, (text, color)| {
        line.add_child(TextComponent::text(text).color_named(*color))
    })
}

fn german(number: f64) -> String {
    number.to_string().replace('.', ",")
}
