# Fährlicht

Startstadt des ersten Landes, aus echten Blöcken gebaut: 7 große Häuser, 30 Wohnhäuser, Leuchtturm, Hafen mit Fähre und 8 Verstecke auf einer Insel mit Steilküste.

| Ordner | Inhalt |
|---|---|
| `konzept` | Konzept als druckbare Seite. `build_pdf.py` macht daraus das PDF. |
| `entwurf` | Begehbares 3D-Modell aus groben Blöcken. Alle Maße stehen in `src/plan.js`. |
| `bau` | Bauprogramm. Es setzt den Entwurf in Blöcke um und prüft das Ergebnis. |

## Bau

    cd bau
    node tools/build.js                                  # baut alles und prüft die Regeln
    node tools/build.js --world ORDNER                   # schreibt dazu die Welt für Minecraft 26.4
    PUMPKIN=/pfad/zu/pumpkin scripts/package.sh ORDNER   # Welt und Server zum Durchlaufen, danach ORDNER/start.sh

Braucht Node 22 und die Blockdaten von Pumpkin. Sie kommen aus dem Cargo-Checkout oder aus dem Ordner in `PUMPKIN_ASSETS`. Vor dem Laden in Pumpkin muss die Welt durch `map-tool import` aus `etappe1/world-import`, `package.sh` macht das mit.

- `src/base` baut Insel, Mauern, Treppen und Straßen, `src/parts` je ein Bauteil, `src/kit` die gemeinsamen Bausätze.
- `src/zones.js` legt fest, welchem Teil jede Zelle gehört. Regeln für neue Teile: `AUFTRAG.md`.
- `src/parts/leuchtturm/panes.js` nennt die 100 Scheiben der Lampe, eine je Land, Land 1 zuerst.

### Übergang zur restlichen Ebene

Eine 60 Blöcke breite Landbrücke führt hinter dem Westtor nach Westen. An der Linie x = -300 übernimmt die Landschaft, der Weg liegt dort auf y 76. Der Generator ersetzt nur die Spitze westlich davon (`NECK` in `plan.js`).

### Auf dem Server beachten

- Das Datapack für das Abendlicht muss beim ersten Start aktiv sein.
- Türen, Falltüren, Zauntore, Hebel und Fässer gehören zur Dekoration. Das Benutzen muss gesperrt sein.
- Vom Pierkopf bis zum Leuchtturm braucht es Sichtweite 12.

### Geprüft am 24.12.2026

- Regeln für die ganze Stadt: gültige Blöcke, fester Halt, nichts schwebt, Wasser geschlossen, jeder Raum und jedes Versteck ohne Springen erreichbar.
- Pumpkin 55df667f: 4.582.483 Blöcke nach dem Laden verglichen, 0 Abweichungen.
- Nach rund fünf Minuten laufendem Server waren 3.160 Blöcke anders. 2.423 davon sind nur der interne Abstandswert von Blättern. 731-mal wuchs Gras unter Büschen nach; diese Stellen setzt das Programm seitdem gleich als Gras. Fünf Grasblöcke wurden zu Erde, ein Farn verschwand.
- Unveränderter Client 26.4 mit Abendlicht: 21 Bilder. Der Leuchtturm ist mit Sichtweite 12 vom Pier aus zu sehen.

Nicht geprüft: viele Spieler gleichzeitig in der Stadt, Sichtweite 12 auf dem vServer und die Plugins aus Etappe 1 bis 3 in dieser Welt.

## Entwurf

    cd entwurf
    node tools/check.js                       # Maße, Überschneidungen, Laufwege, Blick auf den Leuchtturm
    python3 -m http.server 8000               # danach http://localhost:8000 öffnen
    python3 tools/shoot.py CHROME ORDNER      # Bilder aller Aussichtspunkte, braucht playwright
    node tools/map.js KARTE.ppm               # Karte von oben

Ursprung ist die Mitte der Bucht, Westen ist negatives x. `lib/three.module.min.js` ist three.js 0.170.0 (MIT-Lizenz).

## Konzept drucken

    python3 konzept/build_pdf.py CHROME konzept.pdf

## Blöcke auf Pumpkin

Geprüft am 24.12.2026 mit Pumpkin 55df667f: 71 Blockproben, je viermal, fünf Minuten laufender Server. 60 blieben unverändert.

- Gras unter Stein, Treppen und Stufen wird zu Erde.
- Blätter ohne `persistent=true` verschwinden.
- Zuckerrohr, Bambus, Höhlenranken und Weizen wachsen oder verschwinden.
- Ackerboden ohne Wasser trocknet aus, Schnee neben Licht schmilzt.

Nicht geprüft: Änderungen direkt neben einem Block, etwa durch eine Tür.
