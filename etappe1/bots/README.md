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
| `etappe1-bots duel --rounds 5` | Waffe, Ausweichschritt und Gegner aus [Etappe 3](../../etappe3/README.md), mit und ohne 100 ms Ping. Ein Bot weicht aus, einer steht nur. Braucht das gebaute Plugin aus `../../etappe3/plugin`. |
| `etappe1-bots boss` | Testboss gegen 2, 4 und 8 Bots, von denen einer mitten im Kampf geht. `--group 4` prüft nur eine Gruppe. |
| `etappe1-bots enemy-stage --name NAME` | Stellt den Testgegner vor den echten Client, für Aufnahmen. |
| `etappe1-bots place --name NAME` | Stellt eine neue Figur vor das Portal, damit der echte Client dort weitermacht. |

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
- **Der Lasttest** läuft immer gegen einen eigenen Server auf demselben Rechner. Für den vServer fehlt noch die Trennung von Bots und Server.
