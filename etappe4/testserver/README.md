# Gemeinsamer Testserver

Portal, Permadeath und Kampf laufen hier zum ersten Mal zusammen. Jede Figur beginnt auf der Fähre vor [Fährlicht](../faehrlicht/README.md). Hinter dem Landtor im Westen der Stadt liegt die [Musterlandschaft](../landscape/README.md) mit Gegnern und dem Testboss. **Wer stirbt, verliert seine Figur mit allem, was sie trägt.**

| | Ebene A | Ebene B |
|---|---|---|
| Welt | Fährlicht | Musterlandschaft, Seed 7 |
| Kampf | keine Gegner | sieben Gegner am Weg, der nach Westen führt, danach der Testboss |
| Sichtweite | 12 Chunks | 8 Chunks |

Die Musterlandschaft ist nur ein Platzhalter für die spätere Ebene 2. In ihrem Osten steht noch die alte Skizze einer Stadt.

## Spielen

1. Mit Minecraft 26.4 beitreten. Die Figur hat drei Waffen, 16 Brote und volles Leben.
2. Vom Kai geradeaus durch die Stadt nach Westen bis zum leuchtenden Landtor laufen und hindurchgehen.
3. Dem Weg folgen. Besiegte Gegner kommen nach einer Minute wieder.
4. Am Ende des Wegs steht ein Kreis mit einer Lichtsäule. Wer sechs Sekunden darin stehen bleibt, kämpft gegen den Boss. Jeder, der dazukommt, startet die Zeit neu. Wer nicht mitwill, tritt einfach hinaus.
5. Im Bossraum führt das grüne Feld in der Ecke nach vier Sekunden wieder hinaus.

Waffen und Fähigkeiten erklärt [TESTEN.md](../../etappe3/TESTEN.md). Leben kommt nur durch Essen zurück, und neues Brot gibt es erst mit der nächsten Figur.

- **Verbindung weg im Kampf:** Die Figur bleibt zehn Sekunden stehen und kann in dieser Zeit sterben. Wer rechtzeitig zurückkommt, kämpft weiter.
- **Auch ein Sturz** oder Ertrinken kostet die Figur, selbst in der Stadt.
- **Andere Spieler** kann niemand verletzen.
- **Stadt und Landschaft** kann niemand verändern. Auch Türen und Hebel bleiben, wie sie sind, denn viele davon sind Dekoration.

## Starten

Das fertige Paket braucht Linux mit glibc ab 2.38 und Java 25. Im Repo baut `scripts/setup.sh` vorher einmal alles, `scripts/pack.sh DATEI.tar.gz` packt es.

| Befehl | Wirkung |
|---|---|
| `./testserver.sh start` | Zum Ausprobieren: jeder Name darf herein, aber nur vom eigenen Rechner aus |
| `./testserver.sh start --guests` | Nur eingeladene Spieler mit echtem Minecraft-Konto |
| `./testserver.sh invite NAME...` | Lädt Spieler ein, auch sich selbst. Geht auch, wenn der Server steht. |
| `./testserver.sh uninvite NAME...` | Nimmt die Einladung zurück. Wer gerade spielt, fliegt sofort raus. |
| `./testserver.sh guests` | Zeigt die Gästeliste |
| `./testserver.sh status` | Zeigt, was läuft und für wen |
| `./testserver.sh stop` | Speichert und beendet |
| `./testserver.sh reset` | Löscht alle Figuren und stellt beide Welten neu hin. Die Gästeliste bleibt. |

Beide Arten zu starten teilen sich Figuren und Gästeliste. Dieselbe Person hat aber mit und ohne `--guests` verschiedene Figuren, weil nur ein geprüftes Konto seine echte Nummer mitbringt.

`MEMORY_LIMIT_MB` begrenzt den Speicher je Ebene, ohne Angabe sind es 2048. `MAX_PLAYERS` ist 10.

## Für Freunde öffnen

    LISTEN=0.0.0.0 ./testserver.sh start --guests

**Ohne Firewall ist der Server damit sofort aus dem Internet erreichbar.** Ohne `--guests` oder als root weigert sich das Skript. Nach außen lauscht nur der Proxy auf Port 25565, Ebenen und Datenbank bleiben auf 127.0.0.1. Was geschützt ist und was nicht, steht in [ZUGANG.md](../../etappe3/ZUGANG.md) und gilt hier genauso, nur `/probe` gibt es für Gäste nicht.

Bei einer glibc vor 2.38 ersetzt ein Startskript das Programm `tools/pumpkin/target/release/pumpkin`, wie dort unter „Ältere glibc“ beschrieben.

## Wenn eine Ebene stehen bleibt

Ein Plugin darf in Pumpkin nie mit `load_chunk` auf ein Stück Welt warten. Kommt es genau in dem Augenblick an, in dem das Warten beginnt, geht die Meldung verloren, und die ganze Ebene steht für immer. So blieb Ebene B beim Prüfen in drei von weit über hundert Durchläufen stehen, sobald der Bossraum gebraucht wurde. In einem eigenen Test traf es 14 von 1.500 Räumen. Beide Plugins laden deshalb über [`plugin-chunks`](../plugin-chunks/src/lib.rs), das nachsieht, statt zu warten. Damit traf es keinen von 1.500.

Für alles Übrige läuft `scripts/watchdog.sh` mit. Steht die Zeit einer Ebene rund eine halbe Minute oder ist die Ebene abgestürzt, startet er sie neu. Spieler dort müssen neu beitreten und haben den zuletzt gespeicherten Stand. Was er getan hat, steht in `logs/watchdog.log`. Taucht dort etwas auf, bitte zusammen mit dem Log der Ebene aufheben.

## Aufbau

Proxy, Figurendienst und beide Ebenen sind eigene Programme. Auf jeder Ebene laufen zwei Plugins, die auch einzeln funktionieren: `level-plugin` für Figuren und Portal, `combat-plugin` für den Kampf. Was sie sich gegenseitig mitteilen, steht in [`plugin-messages`](../plugin-messages/src/lib.rs):

| Von | An | Nachricht |
|---|---|---|
| Kampf | Figuren | Dieser Treffer kommt von diesem Gegner. So stimmt die Todesursache. |
| Kampf | Figuren | Dieser Spieler hat gekämpft. So bleibt seine Figur bei einem Abbruch stehen. |
| Figuren | Kampf | Diese neue Figur braucht ihre Waffen. |

Orte von Toren, Gegnern und Boss stehen in `config/level-a.toml` und `config/level-b.toml`. Sie gehören zu genau diesen Welten. Mit einer anderen Landschaft müssen sie neu gewählt werden.

## Prüfen

    cd etappe1/bots
    cargo run -- journey    # der ganze Weg einer Figur, braucht den laufenden Server
    cargo run -- guests     # wer hereinkommt und wer nicht, startet den Server selbst
