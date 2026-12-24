# Überwachung

Eine Webseite, die zeigt, wie es Proxy, Ebenen und Figurendienst geht. Sie liest nur mit und kann nichts steuern.

- **Zustand:** Läuft ein Dienst, und antwortet er noch? Eine eingefrorene Ebene fällt nach rund 15 Sekunden auf.
- **Verbrauch:** CPU und RAM je Dienst, dazu Prozessor, Arbeitsspeicher und Speicherplatz des Rechners
- **Ebenen:** Zeit pro Tick und wer gerade dort ist
- **Verlauf:** letzte Stunde alle 5 Sekunden, letzter Tag als Spitzenwert je Minute
- **Tode:** die letzten zehn mit Ursache, Tickabstand und Ping

## Starten

    monitor/scripts/setup.sh    # einmalig, danach die Ebenen neu starten
    monitor/scripts/start.sh    # Seite auf http://127.0.0.1:25680
    monitor/scripts/stop.sh

Die Server kommen aus [Etappe 2](../etappe2/README.md). Die Überwachung läuft unabhängig von ihnen und meldet deshalb auch, wenn alles andere aus ist.

**Von einem anderen Rechner:** Die Seite hat keine Anmeldung und nimmt nur Adressen des eigenen Rechners an. Ein SSH-Tunnel reicht zum Ansehen:

    ssh -N -L 25680:127.0.0.1:25680 SERVER

## Weitere Ebenen

Jeder Dienst ist ein Abschnitt in [config.toml](config.toml). Für eine neue Ebene genügen Name, Beschriftung und `kind = "level"`, wenn sie wie die anderen unter `RUNTIME_DIR/NAME` läuft.

## Woher die Werte kommen

| Wert | Quelle |
|---|---|
| CPU, RAM, Laufzeit | Linux-Kernel (`/proc`), über die PID-Dateien der Startskripte |
| Zeit pro Tick, Spieler je Ebene | Kleines Plugin in jeder Ebene. Es schreibt alle 100 Ticks eine Datei, die Ebene wartet also nie auf die Überwachung. |
| Spieler insgesamt | Abfrage am Proxy, wie in der Serverliste des Spiels |
| Tode, lebende Figuren | Datenbank des Figurendiensts, nur lesend geöffnet |

## Eigener Verbrauch

Gemessen am 24.12.2026 in der Cloud (4 Kerne) mit 20 Bots und Monstern auf zwei Ebenen, je 40 Sekunden:

| | CPU | RAM |
|---|---|---|
| Überwachung, niemand schaut zu | 0,025 % eines Kerns | 5,5 MB |
| Überwachung, eine Seite offen | 0,029 % eines Kerns | 5,6 MB |
| Proxy, beide Ebenen und Figurendienst zusammen | 63 bis 74 % eines Kerns | 830 bis 860 MB |

Das Plugin kostet je Ebene rund 2 MB RAM. Seine CPU-Zeit ging in den Schwankungen der Messung unter. Auf dem vServer ist noch nichts gemessen.

Eine Seite im Hintergrund fragt nichts ab.

## Bekannte Grenzen

- **Verlauf:** liegt nur im Arbeitsspeicher und beginnt nach einem Neustart der Überwachung neu.
- **Nur Linux**, und nur Dienste auf demselben Rechner.
- **Keine Benachrichtigung:** Probleme stehen auf der Seite, niemand wird angeschrieben.
- **Etappe 1 und die Probewelten aus Etappe 3** haben andere Startskripte und laden das Plugin nicht.

## Prüfen

    cargo test -p monitor
