# Etappe 3: Schnittstellen S5 und S6

Stand 25.12.2026, Entwurf 6 (Hinweis und Ton je Phase, Mindestzahl an Markierungen). Beide Schnittstellen sind in `rules` umgesetzt und werden dort von Tests benutzt. Ändern darf sie nur, wer zusammenführt (Spec 9.3).

## Grundsätze

- Die Regeln kennen weder Minecraft noch Pumpkin. Sie bekommen Zahlen und geben Entscheidungen zurück.
- Zeit wird in Ticks gezählt, 20 pro Sekunde. Der Aufrufer übergibt immer den aktuellen Tick. Verspätete Aufrufe verkürzen deshalb nie eine Warnung.
- Kein Zufall. Gleiche Eingaben ergeben immer dasselbe, auch in Tests.
- Leben, Position und Tod verwaltet der Server. Die Regeln sagen nur, ob und wie stark etwas trifft.

## S5: Regelbibliothek (`combat-rules`)

### Spieler: `Fighter`

Eine Instanz pro Spieler, erstellt aus einem `FighterProfile` mit Ausdauer und Ausweichwerten und einer `Weapon`.

| Der Server meldet | Aufruf | Zurück kommt |
|---|---|---|
| Andere Waffe in der Hand | `draw(now, weapon)` | nichts |
| Schlag trifft einen Gegner | `strike(now)` | `Lands` mit Kombostufe, Schaden, Rückstoß, `finisher` und `used_opening`, oder `TooEarly` |
| Schlag ging ins Leere | `miss(now)` | nichts |
| Ausweichtaste gedrückt | `dodge(now)` | `Dashes` mit Tempo und Höhe, `OnCooldown` oder `Exhausted` |
| Schleichen und Rechtsklick | `surge(now)` | `Bursts` mit Fläche, Schaden und Rückstoß, `OnCooldown` oder `Exhausted` |
| Angriff erreicht den Spieler | `defend(now)` | `Hit`, `Evaded` oder `Spared` |
| Anzeige aktualisieren | `status(now)` | Ausdauer, Kombostand, offener Konter |

`MoveKeys::direction(yaw)` rechnet gedrückte Tasten und Blickrichtung in die Richtung des Ausweichens um.

**Zugesichert:**

- `TooEarly` heißt: kein Schaden, die Kombo beginnt neu, die Wartezeit wird nicht länger.
- Schläge bis zu 2 Ticks zu früh zählen noch, weil der Ping schwankt. Schneller wird die Waffe dadurch nicht.
- Ein Waffenwechsel beendet Kombo und Konter und verkürzt nie eine Wartezeit.
- `surge` verbraucht einen offenen Konter, erhält die Kombo und verkürzt nie die Wartezeit der Waffe. Wen die Fläche trifft, prüft der Server mit `Area::contains`.
- Ein Ausweichen zahlt sich höchstens einmal aus, auch wenn ihm mehrere Treffer begegnen.
- Bei `Evaded` und `Spared` darf der Server weder Schaden noch Rückstoß anwenden.

### Rückzug: `Retreat`

Eine Instanz pro Spieler im Bossraum. Der Server ruft in jedem Tick `update(now, is_at_exit)` auf. Am Ausgang füllt sich der Rückzug, sonst läuft er gleich schnell zurück. Bei `is_done()` bringt der Server den Spieler hinaus.

### Waffen: `Weapon`

Eine Datei pro Waffe in `weapons/*.toml`. Eine neue Waffe braucht nur die Datei und einen Eintrag in `plugin/src/fighters/armory.rs`.

| Feld | Bedeutung |
|---|---|
| `name`, `hint` | Anzeigename und ein Satz zur Spielweise |
| `look` | Minecraft-Gegenstand, der das Aussehen liefert |
| `reach` | Reichweite in Blöcken, ohne Waffe sind es 3 |
| `recovery` | Ticks bis zum nächsten Schlag |
| `chain_window` | So lange danach geht die Kombo noch weiter |
| `dodge_cost` | Ausdauer für einen Abstoß mit dieser Waffe |
| `pitch` | Tonhöhe des ersten Schlags |
| `[[steps]]` | Ein Eintrag pro Schlag der Kombo mit `damage` und `knockback` |

### Gegner: `Enemy<Id>`

Eine Instanz pro Gegner, erstellt aus einer Beschreibung (S6). `Id` ist frei wählbar, das Plugin nimmt die Entity-Nummer des Spielers.

In jedem Tick ruft der Server `update(now, senses)` auf. `Senses` enthält die eigene Position, den Anteil des Lebens von 0 bis 1 und alle angreifbaren Spieler. Zurück kommt höchstens eine Aktion:

| Aktion | Was der Server tut |
|---|---|
| `Approach(point)` | Dorthin laufen |
| `Prowl { goal, watched, pace }` | Zwischen zwei Angriffen um den Spieler kreisen und ihn dabei ansehen |
| `Announce { attack, areas, strike_at }` | Stehen bleiben, Flächen markieren, Warnton abspielen |
| `Strike { attack, areas }` | Markierung entfernen, Schlag zeigen, bei `lunge` nach vorn springen |
| `Hit { attack, victims }` | Für jeden Getroffenen `Fighter::defend` fragen und danach Schaden anwenden |
| `ChangePhase(index)` | Wechsel sichtbar machen. Der Gegner greift danach 30 Ticks lang nicht an. |
| `GiveUp` | Leben auffüllen, der Kampf beginnt von vorn |

**Zugesichert:**

- Auf jedes `Announce` folgt genau ein `Strike` mit denselben Flächen, frühestens zum angekündigten Tick. Stirbt der Gegner vorher, räumt der Server die Markierung weg.
- `Hit` kommt 2 Ticks nach `Strike` und nur für Spieler, die beim Schlag und auch jetzt noch in der Fläche stehen. Wer auf dem eigenen Bildschirm gerade noch draußen war, wird nicht wegen des Pings getroffen.
- `push_share()` sagt, welcher Anteil eines Stoßes den Gegner bewegt. Während einer Ankündigung ist er 0, damit Gegner und Markierung zusammenbleiben.
- `Area::outline()` liefert genau den Rand, nach dem `Area::contains()` entscheidet. Was man sieht, ist auch das, was trifft.

### Gruppen: `Group`

Rechnet das Bossleben nach Spec 4.4: `full_health()` für die Gruppe beim Start, `shrink_to(players, health)`, wenn jemand ausfällt. Der Anteil des Lebens bleibt dabei gleich, eine Phase springt also nicht.

## S6: Gegner und Bosse

Eine Datei pro Gegner in `enemies/*.toml`. Neue Gegner aus vorhandenen Formen brauchen keine neuen Regeln, nur einen Eintrag in `plugin/src/enemies/library.rs`.

| Feld | Bedeutung |
|---|---|
| `name` | Anzeigename |
| `body` | Minecraft-Mob, der das Aussehen liefert |
| `health`, `speed` | Leben und Lauftempo, 1.0 ist normal |
| `sight`, `leash` | Sichtweite, größte Entfernung vom Startpunkt |
| `firmness` | Anteil jedes Stoßes, dem der Gegner standhält, 0 bis 1, optional |
| `prowl` | Verhalten zwischen zwei Angriffen, optional: `breather` ist die Verschnaufpause in Ticks, danach umkreist er sein Ziel im Abstand `distance` mit dem Anteil `pace` seines Lauftempos. Ohne die Angabe bleibt er stehen. |
| `[group]` | Nur Bosse: `players` und `health_per_extra_player` |
| `[[phases]]` | `from_health` ist der Lebensanteil, ab dem die Phase beginnt. Die erste beginnt bei 1.0. Freiwillig: `hint` ist ein Satz für die Spieler, `sound` ein Ton, beides beim Wechsel. |

Angriffe stehen als `[[phases.attacks]]` unter ihrer Phase und wechseln sich in dieser Reihenfolge ab. Wer nicht in Reichweite ist, bekommt den nächsten passenden.

| Feld | Bedeutung |
|---|---|
| `name` | Für Protokolle und Todesursache |
| `shape` | `circle` mit `radius`, `cone` mit `length` und `degrees`, `lane` mit `length` und `width` |
| `aim` | `from_enemy`: Fläche beginnt beim Gegner. `at_target`: Kreis um den Spieler. |
| `nearest`, `furthest` | Entfernung, in der der Angriff gewählt wird |
| `wind_up` | Dauer der Ankündigung in Ticks, mindestens 18 |
| `recovery` | Zeit danach bis zum nächsten Angriff in Ticks, die Gelegenheit zum Zuschlagen |
| `damage`, `knockback` | Schaden und Rückstoß vom Gegner weg |
| `lunge` | Sprung des Gegners nach vorn in Blöcken, optional |
| `marks` | `players_per_extra_mark`: je so viele weitere Spieler eine zusätzliche Fläche. `at_least`: nie weniger Flächen als das, solange genug Spieler da sind. Beides optional |
| `warning_sound`, `strike_sound` | Töne nach Minecraft-Namen |

Die Mindestdauer von 18 Ticks sind 800 ms aus der Spec plus 100 ms Ping. Kürzere Warnungen, leere Phasen, unbekannte Felder und unmögliche Formen lehnt schon das Laden ab.

Beim Server heißt ein Gegner wie seine Datei. Diese Marke genügt, damit das Plugin ihn übernimmt:

    /summon minecraft:husk ~ ~ ~5 {Tags:["enemy.schlicklaeufer"],IsBaby:0b}

## Noch offen

- Tod: Bei Etappe 2 anschließen. `Attack::name` und der Name des Gegners sind als Todesursache gedacht.
- Unterbrechen von Angriffen und Schilde gibt es noch nicht.
- Weitere Formen wie Ringe erst, wenn ein Entwurf sie braucht.
