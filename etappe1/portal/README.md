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

Antwortet B nicht, holt A die Figur nach 10 Sekunden zurück.

## Benutzen

Nötig sind Rust ab 1.97, für den Prüfbot zusätzlich Nightly, und Java ab 25.

    scripts/setup.sh                      # einmalig, baut unter anderem Pumpkin
    scripts/start.sh
    (cd gate-check && cargo run --release -- 100)
    scripts/stop.sh                       # mit --reset auch Welten und Figuren löschen

Die Umgebung läuft im Offline-Modus und nimmt nur Verbindungen vom eigenen Rechner an. Sie darf nie aus dem Internet erreichbar sein.
