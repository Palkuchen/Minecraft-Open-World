# Kampfgefühl ausprobieren

Dauert etwa 20 Minuten, mit normalem Minecraft 26.4. Getestet wird nur das **Gefühl** von Waffen, Fähigkeiten und Gegnern. Zahlen, Namen und Aussehen sind Startwerte. Sterben kostet hier nichts.

## Vorher, einmalig

    etappe3/scripts/setup.sh

Baut den Server und das Plugin. Das erste Mal dauert je nach Rechner etwa eine halbe Stunde, also am besten nebenher laufen lassen. Nötig sind Linux, Git und ein aktuelles Rust (`rustup update stable`).

Wer fertige Dateien hat (Linux, glibc ab 2.38), spart sich das Bauen und startet so:

    PUMPKIN=ORDNER/pumpkin PLUGIN=ORDNER/combat_plugin.wasm etappe3/scripts/probe.sh DEIN_MINECRAFT_NAME

## Starten

    etappe3/scripts/probe.sh DEIN_MINECRAFT_NAME

Danach in Minecraft auf `127.0.0.1` beitreten. Der Server ist nur vom eigenen Rechner aus erreichbar. Er prüft keine Anmeldung, also nicht ins Netz stellen. Strg+C beendet ihn, `--fresh` hinter dem Namen beginnt mit einer neuen Welt.

## Steuerung

| Eingabe | Wirkung |
|---|---|
| Linksklick | Schlag. Drei im Takt ergeben eine Kombo, der dritte ist der stärkste. Der Takt ist die normale Schwertanzeige am Fadenkreuz. |
| F (Nebenhand-Taste) | **Abstoß**: kurzer Satz in Laufrichtung, ohne Laufen nach hinten. Kostet Ausdauer. Währenddessen trifft dich kurz nichts. |
| F genau im Moment eines Treffers | **Konter**: Der nächste Schlag macht 50 % mehr Schaden, und ein Teil der Ausdauer kommt zurück. |
| Schleichen + Rechtsklick | **Brandung**: Welle nach vorn, trifft alle vor dir und stößt sie weg. Kostet viel Ausdauer, danach 6 Sekunden Pause. |

Über der Schnellleiste stehen Ausdauer und Kombo. Sie wird goldfarben, solange ein Konter offen ist.

Nach einem Tod auf „Wiederbeleben“ klicken. Die Waffe bleibt.

## Ablauf

| Minuten | Tun | Darauf achten |
|---|---|---|
| 1 | `/probe waffe`, dann in der Luft herumspringen, F in alle Richtungen drücken | Ist der Abstoß zu kurz, zu lang oder genau richtig? |
| 3 | `/probe gegner`, nur weglaufen und Angriffe ansehen | Sieht man rechtzeitig, wo es gefährlich wird und wann der Schlag kommt? |
| 3 | Gegner besiegen, gern mehrmals | Fühlt sich der Dreiertakt gut an? Passt die Dauer des Kampfs? |
| 2 | Absichtlich im letzten Moment F drücken und kontern | Merkt man, dass es geklappt hat? Will man es noch einmal versuchen? |
| 1 | `/probe gegner` zweimal, gegen beide kämpfen | Noch übersichtlich oder schon Chaos? |

## Bitte kurz beantworten

1. Macht der Kampf schon jetzt etwas Spaß, von 1 bis 10?
2. Was hat am meisten gestört?
3. Abstoß: zu kurz, zu lang oder passt? Taste F in Ordnung?
4. Kombo: zu schnell, zu langsam oder passt?
5. Gab es einen Treffer, der sich unfair angefühlt hat? Welcher?

## Brandung ausprobieren

Zwei Gegner aufstellen und beide mit einer Welle erwischen.

1. Lohnt sie sich, oder spart man die Ausdauer lieber fürs Ausweichen?
2. Geht die Tastenkombination im Kampf gut von der Hand?

## Drei Gegner vergleichen

`/probe gegner schlicklaeufer`, `/probe gegner tranwerfer` und `/probe gegner pollerknecht`, erst einzeln, dann gern gemischt.

1. Kämpft man gegen jeden wirklich anders?
2. Nervt der Tranwerfer, weil er wegläuft, oder macht das Jagen Spaß?
3. Ist beim Pollerknecht klar, wann man zuschlagen kann?

## Drei Waffen vergleichen

`/probe waffen` legt alle drei in die ersten Plätze der Schnellleiste. Mit jeder ein- oder zweimal `/probe gegner` besiegen.

1. Welche fühlt sich am besten an, welche am schlechtesten?
2. Spielen sie sich wirklich verschieden?
3. Wirkt der Gegner zwischen seinen Angriffen lebendig?

## Testboss, zu zweit oder mit mehr

Alle bekommen mit `/probe waffen` ihre Waffen und stellen sich nah zusammen. Einer gibt `/probe boss` ein. Der Boss ist ein Platzhalter ohne eigenes Aussehen, es geht nur um den Kampf. Allein kann man ihn sich auch ansehen, er ist aber für mindestens zwei gedacht. Der Testserver ist bisher nur vom eigenen Rechner aus erreichbar, für Freunde fehlt noch ein sicherer Weg dorthin. Den Befehl darf nur, wer Operator ist. Freunde brauchen dafür `/op NAME`.

1. Ist er zu mehreren schaffbar, und fühlt er sich fair an?
2. Merkt man, wann eine neue Phase beginnt?
3. Rückzug ausprobieren: vier Sekunden auf dem grünen Feld in der Ecke. Geht das unter Druck?
4. Wollt ihr freiwillig noch eine Runde?

## Werte ändern

- Waffen: `weapons/`, eine Datei pro Waffe
- Abstoß, Ausdauer, Konter: `rules/src/fighter/catalog.rs`
- Gegner: `enemies/`, eine Datei pro Gegner

Danach `setup.sh` erneut ausführen, das dauert dann nur kurz.
