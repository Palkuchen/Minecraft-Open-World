# Fährlicht

Startstadt des ersten Landes. Noch nicht gebaut: Konzept und 3D-Entwurf warten auf Freigabe.

| Ordner | Inhalt |
|---|---|
| `konzept` | Konzept als druckbare Seite. `build_pdf.py` macht daraus das PDF. |
| `entwurf` | Begehbares 3D-Modell aus groben Blöcken. Alle Maße stehen in `src/plan.js`. |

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
