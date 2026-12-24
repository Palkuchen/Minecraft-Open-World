# Etappe 1: Schnittstelle zwischen Portal und Testbots

Stand 23.12.2026, Entwurf 2. Ports, Versionen, Anmeldung und Koordinaten stehen fest.
Der Startbefehl ist getestet. Vorher einmal `setup.sh` ausführen. Änderungen stehen unten im Verlauf.

## Versionen

| Teil | Version |
|---|---|
| Minecraft (Java) | 26.4 |
| Pumpkin | Commit `55df667f58d52d2f43b1ba3a95325e3e1e7880e4`, drei Commits nach `0.3.0+26.4-26.70` |
| Velocity | 4.4.1 |

## Ports, alle nur auf 127.0.0.1

| Dienst | Port | Für Bots |
|---|---|---|
| Velocity | 25565 | **Hier verbinden** |
| Ebene A | 25601 | Nein, nimmt nur Verbindungen vom Proxy an |
| Ebene B | 25602 | Nein, nimmt nur Verbindungen vom Proxy an |
| Übergabedienst | 25610 | Nein |

## Anmeldung

Offline-Modus, ohne Minecraft-Konto, freier Name mit höchstens 16 Zeichen. Neue Figuren starten auf Ebene A.
Eine Figur wird über ihre UUID erkannt. Ein frischer Bot braucht also einen neuen Namen.
Die Umgebung darf deshalb nie aus dem Internet erreichbar sein.

## Start

    etappe1/portal/scripts/setup.sh     # einmalig, baut Pumpkin, Dienst und Plugin
    etappe1/portal/scripts/start.sh     # startet alles, kehrt zurück, wenn alles bereit ist
    etappe1/portal/scripts/stop.sh      # mit --reset auch Welten und Figuren löschen

## Testwelt

Beide Ebenen sind flach. Der Boden liegt bei y = 63, man steht auf y = 64. Ebene A hat Gras, Ebene B Sand.

| | Ebene A | Ebene B |
|---|---|---|
| Start neuer Figuren | (0.5, 64, 0.5) | keine |
| Portalfläche (Blöcke) | x -1 bis 1, y 64 bis 66, z 10 | x -1 bis 1, y 64 bis 66, z -10 |
| Ankunft aus der anderen Ebene | (x, 64, 7.5) | (x, 64, -7.5) |

- Auslöser: Die Füße der Figur sind in der Portalfläche. Einfach hineinlaufen, kein Klick.
- Hinweg A nach B: vom Start in Richtung +z laufen. Rückweg B nach A: in Richtung -z laufen.
- x innerhalb des Portals und die Blickrichtung bleiben erhalten.

## Ausrüstung neuer Figuren

13 Leben, 17 Hunger (dadurch keine Heilung), Level 3, Eisenschwert mit Schärfe II und dem Namen „Testklinge“ in Slot 0, 5 Brote in Slot 4, Lederschuhe, Schild in der Nebenhand. Monster erscheinen nicht von selbst.

## Was der Client beim Wechsel sieht

Die Verbindung zu Port 25565 bleibt bestehen. Der Client wechselt kurz zurück in die Konfigurationsphase und bekommt danach eine neue Welt mit neuer Entity-ID.
Während der Übergabe nimmt der alte Server keine Aktionen der Figur mehr an.

## Verlauf

- 23.12.2026: Entwurf 1
- 23.12.2026: Ankunft korrigiert. Man kommt direkt vor dem Portal der neuen Ebene an, mit dem Rücken dazu.
- 23.12.2026: Startbefehl getestet, Startausrüstung ergänzt.
- 23.12.2026: Der Weltspawn liegt jetzt am Ankunftspunkt, damit Figuren bei der Ankunft nicht in den Boden sinken. Koordinaten und Ports sind unverändert.
- 23.12.2026: Hinweis für Azalea-Bots: Azalea 0.17.0 meldet die geladene Welt nur einmal pro Verbindung. Nach einem Wechsel ignoriert Pumpkin den Bot deshalb zunächst. Abhilfe steht in `etappe1/portal/gate-check/src/client.rs`.
- 24.12.2026: Pumpkin auf einen Stand mit behobenem Speicherleck umgestellt ([Korrektur](https://github.com/Pumpkin-MC/Pumpkin/pull/4921)). Wer schon eine Testumgebung hat, führt `setup.sh` noch einmal aus. Ports, Koordinaten und Plugin-Schnittstelle sind unverändert.
