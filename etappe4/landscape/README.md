# Musterlandschaft

Ein Stück von 512 × 512 Blöcken, an dem sich entscheiden ließ, ob die Welt das richtige Gefühl trifft. Palkuchen hat die Bilder am 24.12.2026 bestätigt (F7 der Spezifikation). Es ist ein Muster, noch keine fertige Ebene.

    cargo run --release -p landscape -- SEED WELT_ORDNER

Derselbe Seed ergibt immer dieselbe Landschaft, ein anderer eine neue. Der Flusslauf, die Wege und die besonderen Orte liegen fest, Hügel, Küste, Wälder und Blumen ändern sich.

## Was es zu sehen gibt

- **Das Tal:** Ein Fluss läuft vom Bergsee über Wasserfall, Wehre und nasse Wiesen nach Westen, genau auf die Sonne zu.
- **Horizonttor:** Ein zerbrochener Steinbogen über der Mündung.
- **Entdeckungen:** eine Grotte hinter dem Wasserfall, ein alter Baum voller Laternen, ein umgedrehtes Boot als Rastplatz auf der Klippe. Am Weg liegen außerdem eine Windmühle und die alte Schleuse mit Wassermühle.
- **Fährlicht:** nur eine Skizze mit Kai, Terrassen, Häusern unter Schiffsrümpfen, Leuchtturm und Fähre. Die Häuser sind Platzhalter.

## Das Abendlicht

`datapack` hält die Sonne knapp über dem Horizont fest und färbt Himmel, Nebel, Gras und Wasser. Der Server schickt diese Werte beim Beitritt mit. Es braucht weder eine Mod noch ein Resource Pack.

## Auf einen Server bringen

Nie direkt kopieren, sondern immer über den [Weltimport](../../etappe1/world-import/README.md):

    cargo run --release -p map-tool -- import WELT_ORDNER SERVER/world
    cp -r datapack SERVER/world/datapacks/evening

In `pumpkin.toml` das Datapack eintragen, siehe `scripts/pumpkin.toml`.

## Bilder

    PUMPKIN=/pfad/zu/pumpkin scripts/photograph.sh SEED CLIENT_ORDNER NEUER_ORDNER [FILTER]

Startet Server und unveränderten Minecraft-Client und macht an jedem Ort aus `src/viewpoints.rs` ein Bild auf Augenhöhe. Mit `FILTER` nur an Orten, deren Name passt. Den Client lädt `etappe1/bots/client/fetch_client.py`. Braucht Java 25, Xvfb, xdotool, ImageMagick und Mesa.

## Geprüft

- Gleicher Seed, gleiche Landschaft. Aus keinem Gewässer läuft Wasser aus (Tests mit drei Seeds).
- Ein Viertel des Stücks mit `etappe1/world-import` nach dem Laden verglichen: 25,2 Mio. Blöcke, 0 Abweichungen, auch nach Neustart. Nach 30 Sekunden Laufzeit waren 5 Blöcke anders, vor allem Gras, das zu Erde wurde.
- **Falle:** Ohne das Datapack erzeugt Pumpkin rundherum normale Landschaft und setzt deren Gestein in den Rand des Stücks. Im selben Viertel waren das 15.827 Blöcke. Das Datapack muss deshalb schon beim ersten Start aktiv sein.

- Vom Steg aus sind Leuchtturm, Mühlen, Bergsee, Grotte, Laternenbaum, Bootsrast und das Ufer am Horizonttor zu Fuß erreichbar. Gerechnet an der erzeugten Welt mit zwei Seeds, nicht mit Bots gelaufen.

Noch offen: Last mit vielen Spielern und ein echter Lauf mit Bots.
