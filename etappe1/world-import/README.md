# Weltimport

Prüft, ob Pumpkin 0.3.0 eine in Minecraft 26.4 gebaute Welt unverändert übernimmt (T4 der Spezifikation).

**Ergebnis:** Ja, mit einem kleinen Zwischenschritt. 9.830.400 Blöcke verglichen, davon 3.114.354 keine Luft, 37.745 verschiedene Blockzustände: **0 Abweichungen** direkt nach dem Laden. Auch Speichern und Neustart änderten keinen Block.

Ohne den Zwischenschritt geht die gebaute Welt verloren. Minecraft 26.4 speichert den Zustand eines Chunks als `status`, Pumpkin 0.3.0 liest nur `Status` (`crates/pumpkin-world/src/chunk/format/mod.rs`, Zeile 587). Pumpkin hält deshalb jeden Chunk für leer und erzeugt ihn neu. `map-tool import` kopiert die Welt und ergänzt den alten Namen. Alles andere in den Chunks bleibt Byte für Byte gleich.

## Welt übernehmen

    cargo run --release -p map-tool -- import WELT NEUE_WELT

Das Original wird nur gelesen. Die Kopie kommt als Ordner `world` zum Server. Vorher beachten:

- **Version:** Die Welt einmal komplett in Minecraft 26.4 öffnen und aktualisieren. Unbekannte Blocknamen macht Pumpkin ohne Meldung zu Luft (im Quellcode nachgelesen, nicht getestet).
- **Dauerhaft geladene Chunks:** Vor dem Speichern `/forceload remove all` ausführen. Sonst läuft in diesen Chunks beim Serverstart sofort die Spiellogik.

## Prüfen

| Ordner | Inhalt |
|---|---|
| `map-tool` | Baut die Testkarte (`pack`), übernimmt Welten (`import`) und vergleicht (`compare`, `unchanged`) |
| `dump-plugin` | Pumpkin-Plugin. Es schreibt auf, welche Blöcke der Server im Speicher hat. |
| `dump-format` | Gemeinsames Dateiformat |
| `scripts` | Karte erzeugen und Prüflauf |

Die Testkarte ist selbst erzeugt und 160 × 160 Blöcke groß, über die volle Höhe. Darin stehen alle 37.840 Blockzustände einzeln, ein Würfel mit 32³ zufällig gemischten Zuständen und ein kleines Haus mit Truhen, Schildern, Banner und Figuren. Beim Setzen verändert Minecraft einige Zustände selbst, daher sind 37.745 in der gespeicherten Karte.

    java -DbundlerMainClass=net.minecraft.data.Main -jar server.jar --reports    # schreibt generated/reports/blocks.json
    scripts/make_map.sh CLIENT_ORDNER blocks.json AUSGABE                        # Karte liegt dann in AUSGABE/game/saves/testmap
    PUMPKIN=/pfad/zu/pumpkin scripts/check.sh blocks.json KARTE NEUER_ORDNER

`server.jar` und den Client-Ordner gibt es von Mojang, den Client lädt `etappe1/bots/client/fetch_client.py` (kommt mit PR 1). `make_map.sh` braucht außerdem Java 25, Xvfb, xdotool, ImageMagick und Mesa. Die Klicks passen nur zu 26.4.

`check.sh` endet mit einem Fehlercode, wenn nach dem Laden oder über den Neustart auch nur ein Block abweicht.

## Was außer Blöcken verglichen wurde

- **Figuren und Gegenstände am Boden:** 3.522 von 3.522 mit richtiger Art und Position. Weitere Eigenschaften wie Ausrüstung wurden nicht verglichen.
- **Inhalte von Blöcken:** 8.132 verglichen, jeder ist vorhanden. Kisteninhalte, Buch, Banner und Kopf im Testhaus sind gleich. Bei 1.158 Feldern gibt es Unterschiede, vor allem interne Zähler von Öfen und Sculk-Sensoren. Beim Schild ist nur die Schreibweise anders, der Text ist gleich.
- **Verloren:** Die Liste `SpawnPotentials` eines Monster-Spawners. In einem früheren Lauf mit einer anderen Fassung der Karte fehlten auch die Beutetabellen (`LootTable`) von Werfern in Prüfungskammern. Für eigene Dungeons Beute und Gegner deshalb über Plugins setzen oder vorher prüfen.
- **Nicht verglichen:** Biome und Licht.

## Bekannte Grenzen

- **Laufender Server:** Sobald die Zeit läuft, ändert die Spiellogik instabile Stellen, zum Beispiel fließendes Wasser und Lava, Mauern und Prüfungs-Spawner. Nach 30 Sekunden waren das in zwei Karten 18 und 1.214 Blöcke außerhalb des Würfels, bei der zweiten vor allem Wasser. Fertige Karten deshalb nach dem ersten Start ansehen, besonders an Wasser und Höhlen.
- **Karte:** `make_map.sh` baut nicht jedes Mal genau dieselbe Karte. Die Zahlen oben stammen vom ersten Durchlauf, eine zweite Karte hatte 36.416 Zustände und ebenfalls 0 Abweichungen.
- **Neuere Pumpkin-Versionen** lesen `status` vielleicht selbst. Dann entfällt der Zwischenschritt, er schadet aber nicht.
