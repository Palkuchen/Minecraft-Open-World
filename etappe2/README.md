# Etappe 2: Figuren sicher speichern und sterben lassen

- [Datenmodell und Übergabe](DATENMODELL.md)

| Ordner | Inhalt |
|---|---|
| `figures` | Modell, Regeln und Nachrichten. Keine Abhängigkeit von Server oder Datenbank. |
| `keeper` | Dienst mit Datenbank: Figuren, Tode, Chat und Gruppen |
| `level-plugin` | Dünne Schicht für Pumpkin. Liest und setzt Spieler, Gegenstände und Ereignisse. |
| `checks` | Testbots, die auf den echten Servern spielen und die Datenbank prüfen |
| `config`, `scripts` | Einstellungen und Startbefehle |

Bei einem Wechsel auf Minestom bleiben `figures` und `keeper` unverändert. Nur `level-plugin` wird ersetzt.

## Starten

Nur für den eigenen Rechner: Der Proxy läuft ohne Anmeldung bei Mojang und lauscht deshalb nur auf 127.0.0.1.

    etappe2/scripts/setup.sh    # einmalig, baut alles (rund 40 Minuten auf 4 Kernen)
    etappe2/scripts/start.sh    # danach mit Minecraft 26.4 zu 127.0.0.1:25565 verbinden
    etappe2/scripts/stop.sh     # mit --reset auch Welten und Figuren löschen

Der letzte Schritt beim Bau von Pumpkin braucht allein rund 10 GB RAM, unabhängig von der Zahl der Kerne.

Einen Dienst allein starten, anhalten oder abstürzen lassen: `scripts/service.sh start|stop|kill keeper|level-a|level-b|proxy`

Befehle an eine Ebene, zum Beispiel ein Gegner zum Sterben:

    echo "summon minecraft:husk 3 64 3" > .runtime/etappe2/level-a/console

| Schalter für `start.sh` | Wirkung | Standard |
|---|---|---|
| `WORLD_LOCKED` | Niemand kann bauen oder abbauen (F6) | `true` |
| `KEEP_MONEY_ON_DEATH` | Geld geht an die nächste Figur (F5) | `false` |
| `KEEP_STORAGE_ON_DEATH` | Lager geht an die nächste Figur (F5) | `false` |
| `TOKENS_IN_KIT` | Einmalige Testgegenstände in der Startausrüstung | `0` |

## Im Spiel

| Befehl | Wirkung |
|---|---|
| `/gruppe einladen NAME`, `annehmen`, `verlassen`, `zeigen` | Gruppe über alle Ebenen, höchstens 8 |
| `/g TEXT` | Nur an die Gruppe schreiben |

Der normale Chat erreicht alle Ebenen.

## Prüfen

    cargo test -p figures -p keeper
    cd etappe2/checks
    cargo run -- life      # Geburt, Lager, Portal, Tod, neue Figur
    cargo run -- linger    # Verbindungsabbruch im Kampf
    cargo run -- lag       # Serverlag gegen Spielerlag
    cargo run -- social    # Chat und Gruppen über beide Ebenen
    cargo run -- chaos 50  # 50 harte Abbrüche

Jeder Lauf beginnt mit leeren Welten und einer leeren Datenbank in `.runtime/etappe2`.
Ein Fehler lässt sich mit derselben Folge von Zufallszahlen wiederholen: `cargo run -- chaos 50 2412`

## Ergebnisse vom 24.12.2026

Gemessen auf einem Cloud-Rechner mit 4 Kernen, auf dem auch die Bots liefen. Der vServer ist nicht geprüft.

| Prüfung | Ergebnis |
|---|---|
| 50 harte Abbrüche mit 6 Bots | 0 Gegenstände fehlen oder sind doppelt, 0 Figuren durch einen Absturz tot |
| Davon im Kampf, beim Übergeben, am Portal | 40, 41 und 49 Runden, in denen mindestens ein Bot das gerade tat |
| Einmalige Gegenstände in diesem Lauf | 342, davon 82 bei einer anderen Figur als am Anfang |
| Verbindungsabbruch im Kampf | Figur steht 10,0 s |
| Serverlag (Tick im Mittel 167 ms) und Hänger von 1,5 s | Tod zurückgesetzt |
| Leitung mit 750 ms Verzögerung je Richtung | Tod zählt |
| Speichern mit 20 Figuren auf einer Ebene | im Mittel 5 ms, höchstens 10 ms in einem Lauf und 15 ms im anderen |
| RAM mit 20 Bots und 60 Monstern | je Ebene höchstens 270 MB, Dienst 7 MB, Proxy 330 MB |

Zur Gegenprobe wurden 14 Regeln einzeln abgeschaltet, zum Beispiel das Speichern des Bodens. Jedes Mal schlug mindestens ein Test an.

`TOOLS_DIR` legt fest, wo Pumpkin und der Proxy liegen. Ohne Angabe ist es `.runtime/tools`.

## Bekannte Grenzen

- **Zurücksetzen nach einem Absturz:** höchstens 10 Sekunden. Im Kampf gilt der Besitz von zuletzt, aber der Ort und das Leben von vor dem Kampf.
- **Gezogenes Netzwerkkabel:** Der Server merkt es erst, wenn der Client nicht mehr antwortet. Erst dann beginnen die 10 Sekunden.
- **Kurze Ruckler**, die der Server innerhalb von Millisekunden aufholt, gelten nicht als Lag.
- **Ebene oder Dienst aus:** Wer sich dann anmeldet, wird mit einer Meldung abgewiesen. Neue Figuren gibt es nur, solange Ebene A läuft.
- **Truhen, Handwerk im Inventar und das Aufheben von Pfeilen** sind gesperrt, bis ihr Inhalt Teil des gespeicherten Stands ist.
- **Handel** gibt es noch nicht. Geprüft wird das Übergeben über den Boden.
- **Wiedereinstieg in den Bosskampf innerhalb von 60 Sekunden** kommt mit den Bossen in Etappe 3.
- **Beitrittsmeldungen** von Pumpkin erscheinen auf Englisch, auch bei jedem Wechsel.
