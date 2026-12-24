# Etappe 2: Figuren sicher speichern und sterben lassen

- [Datenmodell und Übergabe](DATENMODELL.md)

| Ordner | Inhalt |
|---|---|
| `figures` | Modell, Regeln und Nachrichten. Keine Abhängigkeit von Server oder Datenbank. |
| `keeper` | Dienst mit Datenbank: Figuren, Tode, Chat und Gruppen |
| `level-plugin` | Dünne Schicht für Pumpkin. Liest und setzt Spieler, Gegenstände und Ereignisse. |
| `config`, `scripts` | Einstellungen und Startbefehle |

Bei einem Wechsel auf Minestom bleiben `figures` und `keeper` unverändert. Nur `level-plugin` wird ersetzt.

## Starten

Nur für den eigenen Rechner: Der Proxy läuft ohne Anmeldung bei Mojang und lauscht deshalb nur auf 127.0.0.1.

    etappe2/scripts/setup.sh    # einmalig, baut alles (Pumpkin dauert rund 25 Minuten)
    etappe2/scripts/start.sh    # danach mit Minecraft 26.4 zu 127.0.0.1:25565 verbinden
    etappe2/scripts/stop.sh     # mit --reset auch Welten und Figuren löschen

Einen Dienst allein starten, anhalten oder abstürzen lassen: `scripts/service.sh start|stop|kill keeper|level-a|level-b|proxy`

Befehle an eine Ebene, zum Beispiel ein Gegner zum Sterben:

    echo "summon minecraft:husk 3 64 3" > .runtime/etappe2/level-a/console

| Schalter für `start.sh` | Wirkung | Standard |
|---|---|---|
| `WORLD_LOCKED` | Niemand kann bauen oder abbauen (F6, unbestätigt) | `true` |
| `KEEP_MONEY_ON_DEATH` | Geld geht an die nächste Figur (F5, unbestätigt) | `false` |
| `KEEP_STORAGE_ON_DEATH` | Lager geht an die nächste Figur (F5, unbestätigt) | `false` |
| `TOKENS_IN_KIT` | Einmalige Testgegenstände in der Startausrüstung | `0` |

## Im Spiel

| Befehl | Wirkung |
|---|---|
| `/gruppe einladen NAME`, `annehmen`, `verlassen`, `zeigen` | Gruppe über alle Ebenen, höchstens 8 |
| `/g TEXT` | Nur an die Gruppe schreiben |

Der normale Chat erreicht alle Ebenen.

## Prüfen

    cargo test -p figures -p keeper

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
