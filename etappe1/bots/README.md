# Testbots

Bots mit Azalea 0.17.0 und ein unveränderter Minecraft-Client testen Pumpkin 0.3.0 (Minecraft 26.4) ohne menschliche Hilfe. Nur gegen eigene Testserver verwenden, denn die Bots melden sich ohne Minecraft-Konto an.

## Alles auf einmal

    PUMPKIN=/pfad/zu/pumpkin ./run_all.sh

Vorher einmal `../portal/scripts/setup.sh` ausführen. Jeder Lauf schreibt `run/<Szenario>/report.json` und endet mit einem Fehlercode, wenn eine Prüfung scheitert.

## Szenarien

| Befehl | Was geprüft wird |
|---|---|
| `etappe1-bots combat` | Ein Bot tritt bei, läuft (Position laut Server verglichen), tötet ein Monster, stirbt durch Monster und steigt wieder ein. Startet den Server selbst. |
| `etappe1-bots portal --rounds 100` | Hin und her durch das Portal. Vergleicht Leben, jeden Slot mit allen Eigenschaften und den Ankunftsort. Misst die Zeit vom Beginn des Wechsels bis zu Position und Chunk der neuen Ebene. Braucht die Umgebung aus `../portal`. |
| `etappe1-bots load --bots 20 --mobs 100 --seconds 300` | Dauerkampf auf einer Ebene. Misst Tickzeit, CPU und RAM des Servers. Getötete Monster werden jede Sekunde ersetzt. |
| `etappe1-bots enemy --plugin DATEI --rounds 40` | Ein Bot weicht dem [Testgegner](../enemy/README.md) aus, einer bleibt stehen. Nur der stehende darf getroffen werden. Braucht das gebaute Plugin aus `../enemy/plugin`. |
| `etappe1-bots room` | Bossraum: gemeinsam hinein, einer zieht sich zurück, danach Sieg zu zweit. |
| `etappe1-bots remains` | Laufende Bots zwischen allen Gegnern und dem Testboss, die mitten im Angriff sterben: Von den Bodenmarkierungen darf nichts übrig bleiben. |
| `etappe1-bots access` | Server für Freunde mit seiner echten Konfiguration: Nur eingeladene Spieler mit bestätigtem Konto kommen herein, Gäste haben keine Serverrechte. |
| `etappe1-bots journey` | Eine Figur auf dem [gemeinsamen Testserver](../../etappe4/testserver/README.md): Fähre, Landtor, Gegner, Verbindungsabbruch im Kampf, Boss, Tod und die nächste Figur. Der Server muss laufen. |
| `etappe1-bots guests` | Derselbe Server mit Gästeliste: Nur eingeladene Spieler mit bestätigtem Konto kommen durch den Proxy. |
| `etappe1-bots foes --rounds 5` | Dasselbe für die übrigen normalen Gegner: Sieg ohne Hilfe, Bewegung zwischen den Angriffen, Vorwarnzeit. |
| `etappe1-bots duel --rounds 5` | Waffe, beide Fähigkeiten und Gegner aus [Etappe 3](../../etappe3/README.md), mit und ohne 100 ms Ping. Ein Bot weicht aus, einer steht nur. Braucht das gebaute Plugin aus `../../etappe3/plugin`. |
| `etappe1-bots weapons --rounds 3` | Jede Waffe aus Etappe 3: Kombo, Reichweite, Kämpfe gegen den normalen Gegner und Waffenwechsel. |
| `etappe1-bots boss` | Testboss gegen 2, 4 und 8 Bots, von denen einer mitten im Kampf geht. `--group 4` prüft nur eine Gruppe. |
| `etappe1-bots enemy-stage --name NAME` | Stellt den Testgegner vor den echten Client, für Aufnahmen. |
| `etappe1-bots raid --bots 20 --seconds 7200 --name NAME` | Lasttest auf zwei Rechnern: Bots kämpfen auf beiden Ebenen und tauschen alle 5 Minuten durch das Portal. Braucht `host/measure.py`, siehe unten. |
| `etappe1-bots place --name NAME` | Stellt eine neue Figur vor das Portal, damit der echte Client dort weitermacht. |

## Lasttest auf zwei Rechnern

Die Server laufen auf dem Zielrechner, die Bots auf einem anderen. Die Ports bleiben auf 127.0.0.1, deshalb verbindet ein SSH-Tunnel beide.

    # Zielrechner
    ../portal/scripts/start.sh
    python3 host/measure.py ../../.runtime messung.csv 7205 arenas/flat.json

    # Rechner mit den Bots
    ssh -N -L 127.0.0.1:35565:127.0.0.1:25565 ZIELRECHNER
    etappe1-bots raid --bots 20 --seconds 7200 --name Raid --address 127.0.0.1:35565

Für die Musterlandschaft zuerst die Welt mit `map-tool` importieren und dann:

    LANDSCAPE=/pfad/zur/importierten/welt ../portal/scripts/start.sh
    python3 host/measure.py ../../.runtime messung.csv 7205 arenas/landscape.json
    etappe1-bots raid --arena arenas/landscape.json ...

Beide Ebenen nutzen dann dieselbe Landschaft. Portal und Arena passen nur zu der Welt, die als `musterlandschaft-welt.tar.gz` im Projektordner liegt, denn die Hügel hängen vom Seed ab. Das Portal steht im Tal bei (28, 70, 23) und funktioniert, sein Rahmen aus Quarz erscheint dort aber nicht.

`--swap-seconds` ändert den Takt der Portalwechsel, ein sehr großer Wert schaltet sie ab.

`measure.py` hält 100 Wüstenzombies pro Ebene am Leben, schützt die Bots durch Effekte und schreibt alle 5 Sekunden Tickzeit, CPU und RAM jedes Teils in die CSV-Datei. Jeder Lauf braucht einen neuen Namen oder frische Welten.

### Ergebnis auf dem vServer, 24.12.2026

4 KVM-Kerne, 8 GB RAM. Je 2 Stunden mit 20 Bots, 100 Monstern pro Ebene und rund 480 Portalwechseln, Bots auf einem anderen Rechner.

| | Grenze der Spec | Pumpkin 0.3.0 | Pumpkin `55df667f` |
|---|---|---|---|
| Zeit pro Tick, Mittel (A / B) | 25 ms | 6,4 / 6,2 ms | 6,5 / 6,3 ms |
| Fenster aus 100 Ticks mit P99 über 50 ms (A / B, von 1432) | siehe unten | 3 / 3 | 3 / 3 |
| RAM aller Teile, höchster Wert | 6 GB | 1,55 GB | 0,95 GB |
| RAM in der letzten Stunde | nicht steigend | rund 350 MB mehr | rund 17 MB mehr |

- Die Spec erlaubt 1 % der Ticks über 50 ms. Das schlechteste Fenster hatte ein P99 von 63 ms, kein Fenster ein P95 über 50 ms.
- Pumpkin 0.3.0 behält nach jedem Verlassen eines Servers rund 1 MB ([Issue 4048](https://github.com/Pumpkin-MC/Pumpkin/issues/4048)). `55df667f` ist drei Commits neuer und enthält die [Korrektur](https://github.com/Pumpkin-MC/Pumpkin/pull/4921).
- In beiden Läufen meldete der Testbot verpasste Portale. Ursache waren Bots, die Monstern durch das Portal oder weit weg gefolgt waren. Das ist in `raid` behoben.
- Pumpkin ließ sich auf dem vServer nicht bauen, weil der Arbeitsspeicher nicht reicht. Verwendet wurden die offiziellen Programme.

### Musterlandschaft gegen flache Welten, 24.12.2026

Gleicher Aufbau wie oben, Pumpkin `55df667f`, je 2 Stunden. Auf beiden Ebenen lag die Musterlandschaft.

| | Grenze | Flache Welten | Musterlandschaft |
|---|---|---|---|
| Zeit pro Tick, Mittel (A / B) | 25 ms | 6,5 / 6,3 ms | 7,5 / 8,1 ms |
| Mittleres P99 der Fenster (A / B) | 50 ms | 13 / 12 ms | 16 / 17 ms |
| Schlechtestes P99 eines Fensters | siehe oben | 62 ms | 78 ms |
| Fenster mit P99 über 50 ms (A / B, von 1432) | siehe oben | 3 / 3 | 3 / 5 |
| RAM aller Teile, höchster Wert | 6 GB | 0,95 GB | 0,95 GB |
| Portalwechsel, langsamster | 3 s | 486, 0,50 s | 500, 0,31 s |

- Kein Fenster hatte ein P95 über 50 ms. Der RAM stieg in der letzten Stunde um rund 20 MB.
- Alle Prüfungen von `raid` bestanden. Die Bots kämpften im Tal, mit Hängen, Bäumen und einem Fluss in der Nähe.
- Zwei Läufe davor brachen ab, weil das Bot-Programm beendet wurde und später das WLAN des Bot-Rechners ausfiel.
- Nicht abgedeckt: Erkunden mit ständig neuen Chunks, die Plugins aus Etappe 2 und 3, zwei verschiedene Landschaften.

## Echter Client mit Bildern

    python3 client/fetch_client.py 26.4 CLIENT_ORDNER     # einmalig, lädt von Mojang
    client/film_portal.sh CLIENT_ORDNER AUSGABE           # Bilder und Video vom Portalwechsel
    client/film_enemy.sh CLIENT_ORDNER AUSGABE            # Video vom Testgegner
    client/film_combat.sh CLIENT_ORDNER AUSGABE           # Video vom Kampfsystem
    client/run_client.sh CLIENT_ORDNER HOST:PORT AUSGABE  # nur beitreten

Braucht Java 25, Xvfb, xdotool, ffmpeg, ImageMagick und Mesa. Eine Grafikkarte ist nicht nötig. Fabric wird nicht gebraucht.

## Bekannte Grenzen

- **Wiedereinstieg:** Azalea 0.17.0 vergisst nach dem Tod die geladene Welt, obwohl der Server sie nicht noch einmal schickt. Der Bot fällt danach durch den Boden. Der echte Client hat das Problem nicht. Bots, die nach dem Tod weiterspielen sollen, müssen neu beitreten. Im Lasttest sind sie deshalb durch Effekte unsterblich.
- **Wechsel:** Azalea 0.17.0 meldet nur beim ersten Beitritt, dass die Welt geladen ist. `src/bot/events.rs` gleicht das aus.
- **Bots einer `BotGroup`** teilen sich die Welt und müssen auf demselben Server bleiben.
- **Der Lasttest `load`** läuft immer gegen einen eigenen Server auf demselben Rechner. Für getrennte Rechner gibt es `raid`.
