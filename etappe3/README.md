# Kampfsystem

Erster spielbarer Kern von Etappe 3: drei Waffen, zwei Fähigkeiten, drei normale Gegner. Mit `/probe` ist Permadeath aus, die Figur verliert beim Tod nichts. Zusammen mit Figuren und Portal läuft alles auf dem [gemeinsamen Testserver](../etappe4/testserver/README.md). Ein Testboss in einem schlichten Raum prüft die Technik für Gruppen und Phasen.

**Selbst ausprobieren:** [TESTEN.md](TESTEN.md), etwa 10 Minuten mit normalem Client. **Mit Freunden spielen:** [ZUGANG.md](ZUGANG.md).

## Waffen

| | Netzmesser | Kielklinge | Ankerbeil |
|---|---|---|---|
| Spielweise | schnell und nah | ausgewogen | schwer und weit |
| Kombo | 3, 3, 4, 4, 8 | 5, 6, 10 | 10, 16 |
| Zeit pro Schlag | 0,35 s | 0,6 s | 1,2 s |
| Reichweite | 2,5 Blöcke | 3 Blöcke | 4 Blöcke |
| Abstoß kostet | 28 von 100 | 35 | 42 |
| Schaden pro Sekunde im Takt | 12,6 | 11,7 | 10,8 |

Wer näher heranmuss, macht etwas mehr Schaden und kann öfter ausweichen. Tests achten darauf, dass das so bleibt.

## Fähigkeiten

| | Abstoß | Brandung |
|---|---|---|
| Platz | Bewegung | Angriff |
| Taste | F | Schleichen + Rechtsklick |
| Wirkung | kurzer Satz, im richtigen Moment ohne Schaden und mit Konter | Welle nach vorn: 8 Schaden für alle im Fächer von 5 Blöcken, stößt sie zurück |
| Kosten | 28 bis 42 Ausdauer, je nach Waffe | 40 Ausdauer, danach 6 Sekunden Pause |

Beide zehren von derselben Ausdauer. Wer die Brandung zum falschen Zeitpunkt nutzt, kann danach nur noch einmal ausweichen. Sie unterbricht die Kombo nicht, und ein offener Konter verstärkt sie.

## Gegner

| | Schlickläufer | Tranwerfer | Pollerknecht |
|---|---|---|---|
| Spielweise | bleibt dran, springt heran | hält Abstand, wirft, ist aus der Nähe schwach | schwer und langsam, lässt sich kaum wegstoßen |
| Leben | 40 | 28 | 60 |
| Übt | Fächer und Sprungbahn | Kreis unter den eigenen Füßen | Schlag rundherum und schmale Bahn |

Jeder zeigt Angriffe, die später beim Boss vorkommen. Wer alle drei kennt, hat beim Boss nichts völlig Neues vor sich.

## Testboss

`/probe boss` bringt alle Spieler im Umkreis von 12 Blöcken, höchstens acht, in einen Raum hoch über der Welt. Drei Sekunden später erscheint der Boss.

- **Lebensanzeige** oben am Bildschirm. Name und Farbe zeigen die Phase, etwa „Phase 2 von 3“ in Lila.
- **Phasenwechsel:** Der Boss hält 1,5 Sekunden inne und brüllt. Eine kurze Einblendung sagt, was jetzt neu ist.
- **Rückzug:** vier Sekunden auf dem grünen Feld in der Ecke stehen. Wer ausweichen muss, verliert nur die Zeit, die er weg war. Die anderen kämpfen weiter.
- **Ende:** Nach dem Sieg geht es von selbst zurück. Ist niemand mehr im Raum, verschwindet der Boss, und der nächste Versuch beginnt von vorn.

## In einer größeren Welt

Drei Einstellungen setzen Gegner und Boss an feste Orte, siehe [gemeinsamer Testserver](../etappe4/testserver/README.md). Ohne sie bleibt es bei `/probe`.

| Umgebungsvariable des Plugins | Bedeutung |
|---|---|
| `ENCOUNTERS` | Gegner mit x und z, durch Semikolon getrennt, etwa `schlicklaeufer 62 26; tranwerfer 2 8` |
| `BOSS_ENTRANCE` | Mittlerer Block eines Kreises. Wer darin stehen bleibt, kommt in den Bossraum. |
| `BOSS_ROOM` | Mitte des Bodens im Bossraum, sonst `0 180 0`. Er braucht über 60 Blöcke Abstand zu allen Wegen, weil Gegner Höhenunterschiede nicht beachten. |

## Aufbau

| Ordner | Inhalt |
|---|---|
| [SCHNITTSTELLEN.md](SCHNITTSTELLEN.md) | S5 und S6 aus der Spec: was Regeln, Server und Gegnerdateien voneinander erwarten |
| `rules` | Kampfregeln als reine Rust-Bibliothek mit Tests. Kennt weder Minecraft noch Pumpkin. |
| `weapons` | Eine Datei pro Waffe |
| `enemies` | Eine Datei pro Gegner |
| `plugin` | Pumpkin-Plugin (WebAssembly), verbindet Regeln und Server |
| `scripts` | `setup.sh` baut alles, `probe.sh NAME` startet eine Welt zum Ausprobieren, `friends.sh` den Server für eingeladene Freunde, `pack.sh` packt ihn für einen anderen Rechner |

## Prüfen

    cargo test -p combat-rules
    cd etappe1/bots
    cargo run -- duel --rounds 5 --pumpkin PFAD
    cargo run -- foes --rounds 5 --pumpkin PFAD
    cargo run -- weapons --rounds 3 --pumpkin PFAD
    cargo run -- boss --pumpkin PFAD                      # oder nur eine Gruppe: --group 4
    cargo run -- room --pumpkin PFAD
    cargo run -- access --pumpkin PFAD                    # Zugang für Freunde
    cargo run -- remains --pumpkin PFAD --rounds 8
    PUMPKIN=PFAD client/film_combat.sh CLIENT_ORDNER AUSGABE

## Gemessen am 24.12.2026

| Prüfung | Ergebnis |
|---|---|
| Drei Schläge im Takt | 5, 6 und 10 Schaden. Wildes Klicken macht in derselben Zeit weniger (20 statt 26). |
| Ausweichschritt | 3,35 Blöcke. Der dritte in Folge scheitert an der Ausdauer. |
| Ausweichen im Moment des Treffers | Kein Schaden, der nächste Schlag macht 50 % mehr. Zu früh gedrückt schützt es nicht. |
| Brandung | 8 Schaden und rund 4,5 Blöcke Rückstoß. Nichts ohne Schleichen, nichts nach hinten, kein zweites Mal vor Ablauf der Pause. |
| Ausweichender Bot gegen den Gegner | 5 von 5 Siegen ohne Schaden, ebenso mit 100 ms Ping. 5 bis 12 Sekunden pro Kampf. |
| Stehender Bot gegen den Gegner | Verliert oder überlebt nur knapp |
| Vorwarnung bei 100 ms Ping | Kürzeste 1242 ms, verlangt sind 800 ms. Kein Treffer ohne Markierung. |
| Alle drei Waffen | Kombo und Reichweite wie beschrieben, der ausweichende Bot gewinnt mit jeder. Kämpfe dauern 6 bis 8 Sekunden. Ein Waffenwechsel spart keine Wartezeit. |
| Gegner zwischen zwei Angriffen | Steht höchstens 1 Sekunde still, umkreist danach den Spieler und bleibt dabei im Blickfeld (höchstens 79 Grad gedreht) |
| Tranwerfer | Ausweichender Bot gewinnt 10 von 10 ohne Schaden, 4 bis 7 Sekunden pro Kampf, kürzeste Vorwarnung 1379 ms |
| Pollerknecht | Ausweichender Bot gewinnt 10 von 10 ohne Schaden, 11 bis 12 Sekunden pro Kampf, kürzeste Vorwarnung 1485 ms |
| Testboss mit 2, 4 und 8 Bots, einer geht mittendrin | Besiegt nach rund 130, 67 und 37 Sekunden, beide Phasenwechsel, keine Tode |
| Bossraum mit zwei Bots | Einer zieht sich in 4 Sekunden zurück, der andere kämpft weiter. Der leere Raum hat keinen Boss mehr. Nach einem Sieg (61 bis 63 Sekunden) kommen beide zurück. Beide sehen jeden Phasenwechsel genau einmal. |
| Markierungen nach dem Kampf | 8 Wellen mit je 12 Gegnern und Bossen, die mitten im Angriff sterben, 4 laufende Bots: kein Rest auf einem Bildschirm. Vor der Korrektur waren es am Ende 208 Teile je Bot. |
| Testboss gegen einen stehenden Bot | Bot verliert nach rund 10 Sekunden |

Server und Bots liefen zusammen auf einem Rechner in der Cloud. Der ausweichende Bot verlässt nur die Markierungen zu Fuß. Er zeigt, dass der Kampf fair ist, aber nicht, ob er Spaß macht. Den Ausweichschritt prüfen eigene Messungen.

## Entscheidungen, leicht zu ändern

- Ausweichen liegt auf **F** (Nebenhand tauschen), weil der normale Client keine eigenen Tasten kennt. Nur mit der Waffe in der Hand.
- Die Pause der Brandung zeigt der Client als Schleier über der Waffe, wie bei Enderperlen.
- Jeder der zwei Plätze hat bisher genau eine Fähigkeit. Das Wechseln außerhalb des Kampfs kommt, sobald es mehr gibt.
- Zu frühes Klicken bricht die Kombo ab, statt nur weniger Schaden zu machen.
- Nach einem Treffer gibt es eine halbe Sekunde Schonzeit, damit zwei Gegner niemanden sofort umwerfen.
- Ein Waffenwechsel beendet Kombo und Konter. Sonst wäre ständiges Durchwechseln die stärkste Taktik.
- Zwischen den Angriffen verschnauft der Gegner kurz und umkreist dann den Spieler. Beim Ausholen lässt er sich nicht wegschieben, sonst passt die Markierung nicht mehr zu ihm. Beides steht je Gegner in seiner Datei (`prowl`, `firmness`).
- Bosse bekommen Leben je nach Gruppengröße beim Start. Fällt jemand aus, sinkt es anteilig.
- Der Testboss hat zu zweit 450 statt 300 Leben und kürzere Pausen und markiert ab Phase 2 beide Spieler. Anlass war der erste Kampf mit zwei echten Spielern: 29 Sekunden, niemand gestorben, „ein bisschen zu einfach“. Damit das Leben für 8 Spieler unter der Grenze bleibt, wächst es pro Mitspieler nur noch um 20 %.
- Der Ausgang des Bossraums liegt in einer Ecke, damit kein Rückstoß jemanden versehentlich hinausbringt.
- Namen, Zahlen und Aussehen sind Startwerte. Sie stehen in `weapons/`, `enemies/` und `rules/src/fighter/catalog.rs`.

## Bekannte Grenzen

- **Brandung ohne Täter:** Der Server weiß nicht, wer mit ihr getroffen hat. Besiegt sie einen Gegner, gibt es dafür keine Erfahrung.
- **Kein Angreifer beim Schaden:** Die Plugin-API kennt ihn nicht. Rückstoß und Todesmeldung setzt das Plugin deshalb selbst. Schild und Rüstung sind nicht geprüft.
- **Entfernte Entities:** Entfernt ein Plugin eine Entity, während Pumpkin sie gerade einem Spieler neu zeigt, behält dessen Client sie für immer. `enemies/farewell.rs` schickt das Entfernen deshalb zwei Ticks später noch einmal. Neue Effekte aus Entities sollten denselben Weg nehmen.
- **Todesbildschirm:** Pumpkin 0.3.0 kennt die Regel `immediate_respawn`, wertet sie aber nicht aus. Nach dem Tod muss man auf „Wiederbeleben“ klicken.
- **Bewegung wird nicht geprüft:** Ein veränderter Client könnte schneller laufen oder durch Wände gehen.
- **Gegner sehen durch Wände** und werden nur in der ersten Welt des Servers gesteuert.
- **Bossleben höchstens 1024**, das ist eine Grenze von Minecraft. Für 8 Spieler ist der Testboss mit 990 fast dort. Bei gleichem Tempo pro Kopf fällt er dann schneller als zu zweit. Ein Boss für acht braucht also noch etwas anderes als Leben, etwa weniger Schaden pro Treffer.
- **Bots:** Azalea 0.17.0 kennt eine Aktion aus Minecraft 26.4 noch nicht. Die Taste F wird deshalb mit der passenden Nummer nachgebaut (`etappe1/bots/src/bot/duelist.rs`).
