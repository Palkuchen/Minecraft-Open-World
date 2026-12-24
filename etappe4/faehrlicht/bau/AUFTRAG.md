# Regeln für jedes Bauteil

Der freigegebene Entwurf gilt: Maße in `../entwurf/src/plan.js`, Form und Lage in `../entwurf/src/*.js`, Inhalt und Stil in `../konzept/konzept.html`. Kein Teil ändert Maße, Rohbau oder Zuständigkeiten.

## Aufbau

- Ein Teil ist `src/parts/NAME.js` mit `build(canvas)`. Wird es länger als etwa 150 Zeilen, in `src/parts/NAME/*.js` aufteilen.
- `build` gibt Orte zurück, die man zu Fuß erreichen muss: `[{ name, at: [x, y, z] }]`. Jeder Raum und jede Etage gehört dazu.
- `canvas.set/fill/get/setIfAir` arbeiten in Weltkoordinaten. `canvas.facing("east", [x, y, z])` gibt eine gedrehte Ansicht, deren Vorderseite bei z = 0 liegt und nach Süden zeigt. Zustände werden mitgedreht, Ansichten lassen sich schachteln.
- Zustände wie im Spiel schreiben, fehlende Eigenschaften ergänzt das Programm. Zäune, Scheiben, Mauern und Treppenecken verbinden sich am Ende von selbst.
- Wem eine Zelle gehört, steht in `src/zones.js`. Was außerhalb landet, wird verworfen und gemeldet.
- Gemeinsame Bausätze liegen in `src/kit`. `src/parts/musterhaus.js` ist die Stilvorlage.
- Bezeichner und Kommentare englisch, wenige Kommentare, keine unbenannten Zahlen mit Bedeutung, kleine Module mit einer Aufgabe.

## Koordinaten

Ursprung ist die Mitte der Bucht. Westen ist negatives x, Norden negatives z. `ground` einer Stufe ist der Bodenblock, man steht auf `ground + 1`. Meeresspiegel y 62.

## Bauen

- Nur eigene Formen. Nichts aus fremden Maps und nichts aus Sword Art Online.
- Kein kräftiges Rot, keine Schilder, keine Banner.
- Fenster haben Tiefe, Dächer stehen über, jede Rückseite ist gestaltet.
- Was man betreten kann, ist eingerichtet und hell. Durchgänge sind mindestens 2 hoch und frei.
- Treppen aus Treppenblöcken: Jeder Ort ist ohne Springen erreichbar.
- Verboten, weil es sich auf dem Server verändert: Ranken, Bambus, Zuckerrohr, Setzlinge, lebende Korallen, nicht gewachstes Kupfer, Schnee, Eis, Ackerboden.
- Verboten, weil der Client es ohne Zusatzdaten nicht zeigt: Truhen, Schilder, Banner, Köpfe, Glocken, verzierte Töpfe, Zaubertisch, Portalblöcke. Statt Truhen Fässer nehmen.
- Betten verboten, sie versetzen den Startpunkt. Ersatz: `bed` in `src/kit/furniture.js`.
- Wasser nur in geschlossenen Becken. Laternen, Pflanzen und Türen brauchen echten Halt.

## Prüfen

    node tools/build.js --parts musterhaus,NAME --around NAME --json /tmp/NAME.json

Alle Regeln müssen leer sein, soweit sie das eigene Teil betreffen. Ohne Pier und Steg melden sich Fährmann und Anglerin als nicht erreichbar, bis der Hafen steht. Danach Bilder ansehen: von vorn auf Augenhöhe, von jeder Seite, von hinten, von innen in jedem Raum, von oben.
