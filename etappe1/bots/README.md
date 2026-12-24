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
| `etappe1-bots raid --bots 20 --seconds 7200 --name NAME` | Lasttest auf zwei Rechnern: Bots kämpfen auf beiden Ebenen und tauschen alle 5 Minuten durch das Portal. Braucht `host/measure.py`, siehe unten. |
| `etappe1-bots place --name NAME` | Stellt eine neue Figur vor das Portal, damit der echte Client dort weitermacht. |

## Lasttest auf zwei Rechnern

Die Server laufen auf dem Zielrechner, die Bots auf einem anderen. Die Ports bleiben auf 127.0.0.1, deshalb verbindet ein SSH-Tunnel beide.

    # Zielrechner
    ../portal/scripts/start.sh
    python3 host/measure.py ../../.runtime messung.csv 7205 100

    # Rechner mit den Bots
    ssh -N -L 127.0.0.1:35565:127.0.0.1:25565 ZIELRECHNER
    etappe1-bots raid --bots 20 --seconds 7200 --name Raid --address 127.0.0.1:35565

`--swap-seconds` ändert den Takt der Portalwechsel, ein sehr großer Wert schaltet sie ab.

`measure.py` hält 100 Wüstenzombies pro Ebene am Leben, schützt die Bots durch Effekte und schreibt alle 5 Sekunden Tickzeit, CPU und RAM jedes Teils in die CSV-Datei. Jeder Lauf braucht einen neuen Namen oder frische Welten.

## Echter Client mit Bildern

    python3 client/fetch_client.py 26.4 CLIENT_ORDNER     # einmalig, lädt von Mojang
    client/film_portal.sh CLIENT_ORDNER AUSGABE           # Bilder und Video vom Portalwechsel
    client/run_client.sh CLIENT_ORDNER HOST:PORT AUSGABE  # nur beitreten

Braucht Java 25, Xvfb, xdotool, ffmpeg, ImageMagick und Mesa. Eine Grafikkarte ist nicht nötig. Fabric wird nicht gebraucht.

## Bekannte Grenzen

- **Wiedereinstieg:** Azalea 0.17.0 vergisst nach dem Tod die geladene Welt, obwohl der Server sie nicht noch einmal schickt. Der Bot fällt danach durch den Boden. Der echte Client hat das Problem nicht. Bots, die nach dem Tod weiterspielen sollen, müssen neu beitreten. Im Lasttest sind sie deshalb durch Effekte unsterblich.
- **Wechsel:** Azalea 0.17.0 meldet nur beim ersten Beitritt, dass die Welt geladen ist. `src/bot/events.rs` gleicht das aus.
- **Bots einer `BotGroup`** teilen sich die Welt und müssen auf demselben Server bleiben.
- **Der Lasttest `load`** läuft immer gegen einen eigenen Server auf demselben Rechner. Für getrennte Rechner gibt es `raid`.
