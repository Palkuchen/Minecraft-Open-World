# Portalwechsel zwischen zwei Servern

Zwei Pumpkin-Server (Ebene A und B) laufen hinter einem Velocity-Proxy. Wer in das Portal läuft, wechselt den Server und behält Leben, Inventar, Blickrichtung und die Position im Portal.

## Aufbau

| Ordner | Inhalt |
|---|---|
| `handover` | Übergabedienst. Er legt fest, welcher Server eine Figur gerade besitzt, und speichert ihren Stand. |
| `gate-plugin` | Pumpkin-Plugin (WebAssembly). Es erkennt das Portal, friert die Figur ein und gibt sie ab. |
| `gate-check` | Prüfbot. Er läuft hin und her, misst jeden Wechsel und vergleicht die Figur vorher und nachher. |
| `config`, `scripts` | Testumgebung |

## Ablauf eines Wechsels

1. Die Figur betritt das Portal auf Ebene A. Ab jetzt verwirft Ebene A alle ihre Aktionen.
2. Ebene A gibt den Stand an den Übergabedienst. Die Figur gehört nun niemandem und ist auf dem Weg zu B.
3. Ebene A bittet den Proxy, den Spieler mit B zu verbinden.
4. Ebene B holt die Figur ab und stellt sie vor das Portal.
5. Speichert Ebene A danach noch einmal, lehnt der Dienst das ab. So entstehen keine doppelten Gegenstände.

Antwortet B nicht, holt A die Figur nach 6 Sekunden zurück.

## Benutzen

Nötig sind Rust ab 1.97, für den Prüfbot zusätzlich Nightly, und Java ab 25.

    scripts/setup.sh                      # einmalig, baut unter anderem Pumpkin
    scripts/start.sh
    (cd gate-check && cargo run --release --bin gate-check -- 100)
    scripts/stop.sh                       # mit --reset auch Welten und Figuren löschen

Die Umgebung läuft im Offline-Modus und nimmt nur Verbindungen vom eigenen Rechner an. Sie darf nie aus dem Internet erreichbar sein.

## Störfälle prüfen

`gate-check` enthält ein zweites Programm für Störfälle. Vor jedem Lauf die Umgebung mit `stop.sh --reset` und `start.sh` frisch aufsetzen, sonst zählt `drops` liegen gebliebene Brote mit.

    cd gate-check
    cargo run --bin gate-trouble -- drops name1      # Brot kurz vor, in und nach dem Portal wegwerfen, danach zählen
    cargo run --bin gate-trouble -- closed name2     # vorher Ebene B beenden, die Figur muss zurückkommen
    cargo run --bin gate-trouble -- vanish name3 2   # Verbindung 2 Ticks nach dem Betreten trennen
    cargo run --bin gate-trouble -- visit name3      # danach: Ausrüstung noch vollständig?

## Bekannte Grenzen

- **Serverabsturz:** Figuren werden alle 30 Sekunden, beim Wechsel und beim Verlassen gespeichert. Ein Absturz setzt eine Figur also um bis zu 30 Sekunden zurück. Gegenstände, die in dieser Zeit den Besitzer gewechselt haben, können dadurch fehlen oder doppelt sein.
- **Anmelden:** Wer sich neu verbindet, landet immer auf Ebene A, auch wenn die Figur zuletzt auf B war. Ist A aus, kommt man nicht herein.
- **Ladebildschirm:** Der normale Client zeigt beim Wechsel rund eine Sekunde lang „Reconfiguring...“ und „Loading terrain...“, danach kurz nur Himmel (Messung der Testbots). Ohne Ladebildschirm geht es mit diesem Aufbau noch nicht.
- **Zeiten:** Gemessen auf einem einzigen Rechner mit flachen Welten und einem Spieler.
