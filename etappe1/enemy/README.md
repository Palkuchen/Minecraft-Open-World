# Testgegner

Technischer Platzhalter, der klärt, ob die Plugin-API von Pumpkin 0.3.0 für eigene Bosse reicht (T3 der Spezifikation). Der Gegner läuft auf den nächsten Spieler zu, markiert 1,5 Sekunden lang einen Kreis am Boden und trifft dann alle, die noch darin stehen.

**Ergebnis:** Die API reicht dafür, Pumpkin musste nicht geändert werden. Zwei Lücken stehen unten.

## Aufbau

| Ordner | Inhalt |
|---|---|
| `rules` | Verhalten als reine Rust-Bibliothek mit Tests. Kennt weder Minecraft noch Pumpkin. |
| `plugin` | Pumpkin-Plugin (WebAssembly). Es verbindet die Regeln mit Figur, Kreis, Geräuschen und Schaden. |

Reichweite, Radius, Zeiten und Schaden stehen oben in `plugin/src/keeper.rs`.

## Benutzen

    cargo test -p enemy-rules
    (cd plugin && cargo build --release)     # target/wasm32-wasip3/release/enemy_plugin.wasm

Die Datei in den Ordner `plugins` des Servers legen, dann im Spiel:

    /summon minecraft:husk ~ ~ ~5 {Tags:["test_enemy"],IsBaby:0b}

Prüfen mit Bots und filmen mit dem echten Client, Befehle in [etappe1/bots](../bots/README.md):

    etappe1-bots enemy --pumpkin PFAD --plugin PFAD/enemy_plugin.wasm --rounds 40
    PUMPKIN=PFAD client/film_enemy.sh CLIENT_ORDNER AUSGABE

## Gemessen

- 40 Angriffe hintereinander: Der stehende Bot wird 40-mal getroffen, der ausweichende kein einziges Mal. Beide standen zu Beginn jedes Angriffs im Kreis.
- Die Warnung ist beim Bot mindestens 1453 ms lang sichtbar.
- Stirbt der Gegner während der Ankündigung, verschwindet der Kreis und niemand nimmt Schaden.
- Ein Server-Tick dauert im Mittel 1,5 ms ohne Gegner und 2,9 ms mit 25 Gegnern.

Alles auf einem Rechner in der Cloud, Server und Bots zusammen. Beim echten Client sind Kreis, Gegner, Namensschild und Treffer sichtbar.

## Lücken der Plugin-API

- **Eigene KI-Ziele starten nie.** Man kann sie anmelden, aber Pumpkin fragt sie nicht, ob sie loslegen wollen: `can_start` und `should_continue` liefern in `crates/pumpkin-wasm-host/src/mob.rs` (ab Zeile 296) fest `false`. Umgehung: Das Plugin löscht die eingebauten Ziele und steuert den Gegner in jedem Tick selbst. Laufen, Stehenbleiben und Hinschauen klappen so.
- **Schaden hat keinen Angreifer.** `damage` nimmt nur Menge und Art (`living_entity.rs`, Zeile 625, und `player.rs`, Zeile 3631). Der Rückstoß geht deshalb nicht verlässlich vom Gegner weg. Im Video schiebt er die Figur sogar an ihm vorbei. Wahrscheinlich fehlen auch der Name des Gegners in der Todesmeldung und das Blocken mit dem Schild, das ist nicht getestet. Für den Kampf sollte das Plugin den Rückstoß selbst setzen.

## Bekannte Grenzen

- Nur die erste Welt des Servers wird betreut.
- Der Gegner zielt immer auf den nächsten Spieler, ohne Sichtprüfung durch Wände.
- Mehrere Phasen, viele Angriffe zugleich und Gruppen von Spielern sind noch nicht erprobt.
