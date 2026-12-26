use std::sync::Arc;

use combat_rules::enemy::Description;
use pumpkin_plugin_api::{
    Player, TextComponent,
    boss_bar::{BossBar, BossBarColor, BossBarDivision},
    text::NamedColor,
};

use crate::enemies::Watched;

/// One look for every phase.
const LOOKS: [(BossBarColor, NamedColor); 3] = [
    (BossBarColor::Yellow, NamedColor::Yellow),
    (BossBarColor::Purple, NamedColor::LightPurple),
    (BossBarColor::Red, NamedColor::Red),
];
/// Fading in, staying and fading out, in ticks. The boss pauses about as long.
const PHASE_TITLE_TIMES: (i32, i32, i32) = (3, 30, 7);
/// Seamless from one second to the next.
const BOSS_WARNING: &str = "Der Kreis führt zum Testboss. Wer dort stirbt, verliert seine Figur.";
const COUNT_DOWN_TIMES: (i32, i32, i32) = (0, 25, 5);
/// The times of Minecraft itself.
const USUAL_TITLE_TIMES: (i32, i32, i32) = (10, 70, 20);

/// Shows everybody in the room how far the boss is.
pub struct Display {
    boss: Arc<Description>,
    bar: BossBar,
}

impl Display {
    pub fn new(boss: Arc<Description>) -> Self {
        let bar = BossBar::new(
            bar_title(&boss, 0),
            look_of(0).0,
            BossBarDivision::Notches10,
        );
        Self { boss, bar }
    }

    pub async fn add(&self, player: Player) {
        self.bar.add_player(player).await;
    }

    pub async fn remove(&self, player: Player) {
        self.bar.remove_player(player).await;
    }

    pub async fn update(&self, before: Option<Watched>, now: Watched) {
        self.bar.set_health(now.share).await;
        let phase_before = before.map_or(0, |before| before.phase);
        if phase_before == now.phase {
            return;
        }
        let (color, text_color) = look_of(now.phase);
        self.bar.set_title(bar_title(&self.boss, now.phase)).await;
        self.bar.set_color(color).await;
        if now.phase > phase_before {
            let hint = self.boss.phases[now.phase].hint.as_deref();
            for player in self.bar.get_players().await {
                announce(
                    &player,
                    &format!("Phase {}", now.phase + 1),
                    text_color,
                    hint.unwrap_or_default(),
                    PHASE_TITLE_TIMES,
                );
            }
        }
    }

    pub async fn celebrate(&self) {
        self.bar.set_health(0.0).await;
        for player in self.bar.get_players().await {
            announce(
                &player,
                "Geschafft!",
                NamedColor::Green,
                "Gleich geht es zurück",
                USUAL_TITLE_TIMES,
            );
        }
    }
}

pub fn welcome(player: &Player, hint: &str) {
    announce(
        player,
        "Mach dich bereit",
        NamedColor::Gold,
        hint,
        USUAL_TITLE_TIMES,
    );
}

pub fn warn_of_boss(player: &Player) {
    let text = TextComponent::text(BOSS_WARNING).color_named(NamedColor::Gold);
    player.send_system_message(text, false);
}

pub fn count_down(player: &Player, seconds: i64) {
    announce(
        player,
        &format!("Bosskampf in {seconds}"),
        NamedColor::Gold,
        "Abbrechen: Kreis verlassen",
        COUNT_DOWN_TIMES,
    );
}

pub fn refuse(player: &Player, reason: &str) {
    announce(
        player,
        "Noch nicht",
        NamedColor::Gray,
        reason,
        USUAL_TITLE_TIMES,
    );
}

fn bar_title(boss: &Description, phase: usize) -> TextComponent {
    let (name, count) = (&boss.name, boss.phases.len());
    TextComponent::text(&format!("{name} · Phase {} von {count}", phase + 1))
}

fn look_of(phase: usize) -> (BossBarColor, NamedColor) {
    LOOKS[phase.min(LOOKS.len() - 1)]
}

fn announce(
    player: &Player,
    title: &str,
    color: NamedColor,
    subtitle: &str,
    (fade_in, stay, fade_out): (i32, i32, i32),
) {
    player.send_title_animation(fade_in, stay, fade_out);
    player.show_subtitle(TextComponent::text(subtitle).color_named(NamedColor::White));
    player.show_title(TextComponent::text(title).color_named(color));
}
