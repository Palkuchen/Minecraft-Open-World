# Dämmerweit (Arbeitstitel): Spezifikation

Entwurf 3, 23.12.2026. Etappe 1 hat das Startsignal. Diese Spec enthält noch keine eigenen Testergebnisse.

**So liest du den Status:**

| Zeichen | Bedeutung |
|---|---|
| **[P]** | Von Palkuchen so gesagt oder bestätigt |
| **[A]** | Annahme von Claude, wartet auf Bestätigung |
| **[V]** | Vorschlag von Claude mit Begründung, frei änderbar |

Zahlen mit [V] sind Startwerte zum Ausprobieren und keine Messergebnisse.

## 1. Ziel

Ein Koop-Rollenspiel in Minecraft, in dem man eine Welt Ebene für Ebene erkundet und Bosse in Gruppen besiegt. Wer stirbt, verliert seine Figur. [P]

**Richtung [P]:** Das Spiel soll sich deutlich nach Sword Art Online anfühlen, ohne eine 1:1-Kopie zu sein. Gemeint ist das Gefühl, in einer großen Onlinewelt zu leben, die man gemeinsam Stück für Stück öffnet. Abschnitt 4.1 übersetzt das in eigene Orte, Regeln und Bilder.

**Rangfolge, wenn sich Ziele widersprechen [P]:**

1. **Erkunden und Schönheit.** Man bleibt stehen, weil ein Ort schön ist, und hinter jeder Ecke wartet etwas Neues.
2. **Kampf gegen Monster und Bosse.** Er geht über Vanilla hinaus und fühlt sich trotzdem nach Minecraft an.
3. **Nervenkitzel durch Permadeath.** Er ist wichtig, aber zweitrangig.
4. **Wirtschaft.** Sie läuft im Hintergrund.

**Erster großer Erfolg [P]:** Zwei Ebenen laufen auf zwei getrennten Servern und sind gleichzeitig bespielbar. Es fühlt sich wie ein einziges Spiel an, auch wenn zunächst nur ein bis zwei Freunde mitspielen.

**Eigentlicher Test des Projekts [P]:** Wie weit kommt ein Solo-Dev mit KI bei einem Vorhaben, an dem größere Hobbyteams gescheitert sind?

**Abbruchkriterium [P]:** Läuft das Spiel nicht auf dem vorhandenen kleinen vServer mit etwa 8 GB RAM, wird es nicht weiterverfolgt. Was „läuft“ bedeutet, legt Etappe 1 mit Zahlen fest.

## 2. Umfang

### 2.1 Erste spielbare Fassung

- Zwei Ebenen, jede als eigener Serverprozess [P]
- Portale zwischen den Ebenen [P]
- Je Ebene eine Stadt, eine Landschaft, ein Dungeon und ein Boss [V]
- Anfängerkämpfe, die man allein schafft, und Bosse für 2 bis 8 Spieler [P]
- Mehrere Waffenarten und ein bis zwei aktive Fähigkeiten, vor allem für Bewegung [P]
- Level, Werte und Waffenübung [P für Level, V für den Rest]
- Permadeath mit klaren Regeln für Verbindungsabbruch, Lag und Absturz [P]
- Gemeinsamer Chat und Gruppen über beide Ebenen [V]
- Beitritt mit normalem Minecraft-Client und Resource Pack [P für den Client, V für das Pack]
- Ausgelegt auf etwa 20 Spieler gleichzeitig [P]

### 2.2 Später

- Weitere Ebenen, langfristig ein ganzes Spiel mit dem Vorbild von 100 Ebenen [P]
- Mehrere Hundert bis Tausende Spieler auf mehreren Rechnern [P]
- Eigene kleine Client-Mod für direktere Eingaben und bessere Darstellung [P]
- Treppe oder Aufstieg ohne jeden Schnitt [P]
- Schönerer Todesbildschirm per Resource Pack [P]
- Öffentlicher Betrieb [P]
- Server im Browser steuern, etwa starten, stoppen und Spieler verwalten [V]. Die [Überwachung](../monitor/README.md) zeigt bisher nur an [P]. Steuern braucht vorher eine Anmeldung.

## 3. Nicht-Ziele

| Nicht-Ziel | Grund |
|---|---|
| 100 Ebenen am Anfang [P] | Schon die ersten Ebenen haben frühere Projekte überfordert. |
| Ausbrechen aus dem Minecraft-Rahmen, etwa mit Custom Models überall [P] | Das hat Leistung und Umfang früherer Projekte gesprengt. |
| Nachbau von Sword Art Online [V] | Siehe Entscheidung E1. |
| Fliegende Festung als Welt [P] | Die Welt bleibt eine Kette von Ländern (siehe 4.1). |
| Nahtlose Treppe zwischen Servern [P] | Zukunftsmusik, Portale reichen. |
| Client-Mod in der ersten Fassung [P] | Der Einstieg soll mit normalem Client gehen. |
| Spieler gegen Spieler [V] | Der Kern ist PvE. Mit Permadeath wäre PvP eine Einladung zum Schikanieren. |
| Ausgebaute Wirtschaft, Auktionshaus, Handwerksberufe [P für „im Hintergrund“] | Lenkt vom Kern ab. |
| Freies Bauen und Abbauen in der Welt [P] | Schützt schöne Orte, spart Speicherzugriffe und macht die Neugenerierung einfach. |
| Eine Ebene auf mehrere Server aufteilen [V] | Eine Ebene pro Server genügt für die ersten Ziele. |
| Boss-Schwierigkeit mit vielen Toden bis zum Sieg [P] | Passt nicht zu Permadeath. |

## 4. Spielentwurf

### 4.1 Weltgefühl

**Was erreicht werden soll [P]:** das Gefühl von SAO, eine Startstadt mit zentraler Rolle und Bosse, die im Gedächtnis bleiben.

**Wie es erreicht wird [V]:** Übernommen wird die Wirkung, nicht die Vorlage. Ort, Name, Aussehen und Boss sind jeweils eigene Entwürfe (siehe E1).

#### Was an so einer Welt packt

| Wirkung | Eigene Umsetzung | Woran man merkt, dass es klappt |
|---|---|---|
| **Ankommen.** Alle beginnen am selben großen, sicheren Ort. | Die Hafenstadt Fährlicht. Kein Kampf, kein Schaden, keine Ausnahme. | Neue Spieler schauen sich mindestens 10 Minuten um, bevor sie hinausgehen. |
| **Gemeinsam vorankommen.** Jeder Bosssieg verändert die Welt für alle. | Fällt ein Boss, wandert die Sonne für alle sichtbar ein Stück weiter, und das nächste Land öffnet sich. | Auch Spieler, die nicht dabei waren, kommen zum Öffnen oder reden danach darüber. |
| **Eine Frontlinie.** Vorne ist es ungewiss, hinten vertraut. | Im neuesten Land fehlen Karte, Wege und Rastplätze. Spieler tragen Funde für alle in die Karte ein. | Spieler fragen in Fährlicht, was vorne los ist. |
| **Der Abend vor dem Boss.** Man plant, zweifelt und geht gemeinsam los. | Vor jedem Bossraum liegt ein sicherer Rastplatz mit Feuer, Kochstelle und Blick auf den Kampfort. | Gruppen bleiben dort freiwillig einige Minuten und sprechen sich ab. |
| **Alltag neben Gefahr.** Man kann in dieser Welt auch einfach leben. | Angeln, Kochen, kleine Spiele, Aussichtsplätze. Nichts davon ist Pflicht für den Fortschritt. | Mindestens ein Teil jedes Spielabends vergeht ohne Kampf. |
| **Leben, das zählt.** Vorsicht wird zu einer echten Entscheidung. | Permadeath mit fairen Regeln (siehe 4.7). | Spieler kehren auch einmal um und ärgern sich nicht darüber. |
| **Ein Interface, das verschwindet.** Man sieht die Welt und keine Tabellen. | Draußen nur eine schmale Anzeige für Leben und Ausdauer. Alles andere öffnet man bewusst. | Auf Screenshots draußen verdeckt die Anzeige kaum etwas von der Welt. |

**Worauf sich das stützt:**

- Onlinewelten können ein [„dritter Ort“](https://academic.oup.com/jcmc/article/11/4/885/4617703) neben Zuhause und Arbeit sein. Stammgäste und lockere Stimmung prägen ihn stärker als Grafik. Die Studie warnt auch: Eine leere Welt wirkt wie eine leere Bar. Fährlicht muss deshalb für 3 bis 20 Spieler gebaut sein, nicht für Tausende.
- In World of Warcraft trugen 2006 ganze Server Vorräte zusammen, um [ein Tor zu öffnen](https://pcgamer.com/destiny-2-game-director-luke-smith-talks-about-wows-most-ambitious-world-event-ever). Ein Beteiligter beschreibt das noch Jahre später als prägend. Im entscheidenden Moment lief es aber wie eine Diashow. Das Öffnen eines Landes braucht also einen eigenen Lasttest.
- Sichere Räume wirken nach Aussagen von [Entwicklern](https://www.pcgamer.com/the-art-of-crafting-the-perfect-videogame-safe-room) durch den Wechsel aus Spannung und Erholung. Sie müssen klar getrennt sein, und die Sicherheit darf nie gebrochen werden.
- Beim neueren Zelda folgten in einem frühen Test rund 80 % der Spieler nur dem vorgegebenen Weg. Besser wurde es durch [viele unterschiedliche Blickpunkte](https://gmtk.substack.com/p/how-nintendo-solved-zeldas-open-world), zwischen denen man selbst wählt, und durch Berge, die Neues erst nach und nach zeigen.

Zum Genre selbst gab es kaum belastbare Untersuchungen. Die Auswahl der sieben Wirkungen ist daher eine begründete Einschätzung.

#### Die Welt: ein sehr langer Abend [V]

**Bestätigt [P]:** Aussehen und Stimmung, wie sie die Bilder der Musterlandschaft zeigen (F7). Geschichte, Namen und Bosse bleiben Vorschläge.

Die Sonne ist vor langer Zeit am Horizont hängen geblieben. Hinter den Reisenden wird es langsam Nacht, vor ihnen liegt immer noch Abendlicht. Also zieht man **nach Westen, der Sonne nach**.

- Die Welt ist eine Kette von Ländern, getrennt durch Meere aus Nebel (Ränder siehe 4.2). „Ebene“ ist der Arbeitsbegriff in dieser Spec, im Spiel heißt es **Land**.
- Jedes Land unter freiem Himmel hat seine eigene Abendstimmung, vom goldenen Nachmittagslicht bis zum letzten violetten Streifen.
- Am Westrand jedes Landes steht ein **Horizonttor**. Es öffnet sich, wenn der Boss besiegt ist.
- Das ferne Ziel ist der Ort, an dem die Sonne endlich untergeht, damit wieder ein Morgen kommen kann. Die Kette kann mit der Zeit beliebig wachsen, auch auf 100 Länder.

#### Startstadt: Fährlicht [V]

Eine Hafenstadt an der Küste von Ebene 1. Weit draußen auf dem Meer liegt Nebel. Neue Figuren kommen dort mit der Fähre an.

- **Form:** Häuser, Gärten und Stege steigen an einem Hang vom Hafen hinauf. Viele Dächer sind umgedrehte Schiffsrümpfe.
- **Mittelpunkt:** Ein Leuchtturm. Mit jedem geöffneten Land bekommt sein Licht eine weitere Farbe.
- **Rolle:** Alle offenen Tore führen hierher zurück. Hier findet man Gruppen, Neuigkeiten von der Front, Essen, Handel und kleine Spiele.
- **Erster Blick:** Die Fähre fährt aus dem Nebel direkt auf Stadt, Leuchtturm und Abendsonne zu.
- **Größe:** Etwa 350 × 350 Blöcke [P], quer durch gerannt gut eine Minute. So begegnen sich auch wenige Spieler.

#### Zwei erste Bosse [V]

Beide entstehen aus ihrem Ort und einer Mechanik. Namen und Zahlen sind Arbeitsstände.

| | **Grundel, die Schleusenlast** | **Der Glockenhirt** |
|---|---|---|
| **Land** | Schleusenland: Kanäle, Mühlen, nasse Wiesen | Glockenhöhen: windige Hügel mit Steinherden |
| **Ort** | Ein altes Schleusenbecken | Ein Hang mit drei großen Glocken |
| **Wesen** | Ein riesiges Panzertier, an dem ein zerbrochenes Schleusentor festgewachsen ist | Ein blinder Hirte aus Stein, der nur hört |
| **Kernidee** | Der Wasserstand entscheidet. Bei Hochwasser ist Grundel schnell und geschützt, bei Niedrigwasser liegt die weiche Seite frei. | Lärm entscheidet. Sprinten lockt ihn an, Schleichen macht unsichtbar. |
| **Zusammenspiel** | Ein Teil der Gruppe bedient Winden, der andere hält Grundel vom Beckenrand fern. | Wer eine Glocke läutet, zieht ihn auf sich und verschafft den anderen Zeit. |
| **Steigerung** | Eine Winde bricht, und das Wasser wechselt schneller. | Windböen übertönen alles und erlauben kurze Sprints. Seine Steinherde wacht auf. |
| **Lehrt** | Ankündigungen lesen, Position halten | Ruhe bewahren, sich absprechen |
| **Mehr Spieler** | Mehr Winden und Treibgut, das man abwehren muss | Mehr Herdentiere und Glocken, die nach dem Läuten verstummen |

Beide nutzen Eingaben, die der Server ohne Mod erkennt: Laufen, Sprinten, Schleichen, Angreifen und Benutzen. Der Glockenhirt darf sich nicht wie Minecrafts Warden anfühlen, der ebenfalls nach Gehör jagt. Der Unterschied liegt in den Glocken und im Wind.

#### Bildsprache fürs Resource Pack [V]

- **Farben:** Bernstein und Rosé im Licht, tiefes Blaugrün im Schatten. Kräftiges Rot ist nur für Gefahr reserviert.
- **Form:** Vanilla-Auflösung von 16 × 16 Pixeln, damit alles nach Minecraft aussieht.
- **Wiederkehrende Zeichen:** Laternen, Horizontlinie, Bootsholz und vom Wind gebogene Bäume.
- **Orientierung:** Warmes Licht heißt sicher. Kaltes Licht heißt Vorsicht.
- **Anzeige:** Leben und Ausdauer als dünne Horizontlinie am unteren Rand, mit einer kleinen Sonne, die bei Verletzung sinkt.
- **Angriffsankündigungen** sind immer auch an Form und Ton erkennbar, nicht nur an der Farbe.
- **Klang:** Wenige, ruhige Instrumente draußen, wärmer und voller in der Stadt. Alle Stücke werden neu geschrieben.

#### Regel für Entdeckungen [V]

Auf jedem Weg soll man etwa alle 60 bis 90 Sekunden etwas bemerken können. Das kann ein Monster, ein Minispiel, ein Geheimnis oder einfach ein schöner Ort sein. Nicht jeder Fund braucht eine Belohnung. Von jedem wichtigen Punkt aus sind mindestens zwei weitere lohnende Ziele zu sehen.

### 4.2 Wie Ebenen entstehen

| Teil | Methode | Status |
|---|---|---|
| Landschaft | Prozedural erzeugt, geprüft, dann fest gespeichert | [P] |
| Städte | Gezielt gebaut, mit KI-Unterstützung | [P] |
| Dungeons | Vorgefertigte Räume, prozedural aneinandergehängt | [P] |
| Bossräume | Vollständig von Hand gestaltet | [V] |
| Besondere Orte | Handgebaute Teile, von Regeln in die Landschaft gesetzt | [V] |

**Größen [P]:** Die Länder beginnen klein, werden zur Mitte hin riesig und schrumpfen danach wieder. Das darf man später überdenken, wenn es keinen Sinn ergibt.

| Teil | Größe in Blöcken, ungefähr |
|---|---|
| Startstadt | 350 × 350 |
| Ebene 1 | 1.500 × 1.500 |
| Ebene 2 | 2.000 × 2.000 |
| Mittlere Ebenen | bis 5.000 × 5.000 |
| Letzte Ebene | nur ein großer Bosskampfplatz |

**Ebenen und ihre Ränder [P]:**

- **Ebene 1** ist eine echte Insel im Meer, mit Fährlicht an der Küste.
- **Hinter jedem Portal** liegt eine eigene kleine Welt. Manche sind weite Länder unter freiem Himmel, andere abgeschlossene Welten unter der Erde, die so groß sind, dass man es kaum merkt.
- **Unter freiem Himmel ist der Rand Nebel.** Das Land bricht als Klippe ab, darunter liegt ein Nebelmeer. Im Spiel erklärt: Nur wo noch Abendlicht hinfällt, gibt es festen Boden.
- **Unter der Erde ist der Rand Fels.**
- **Ein Sturz in den Nebel ist nie tödlich.** Der Nebel trägt einen zum letzten sicheren Ufer zurück und kostet einen Teil des Lebens, aber nie das letzte Herz. Wer auf Ebene 1 zu weit hinausschwimmt, kommt genauso an der Küste wieder heraus.

Die Landschaft wird nur zu festen Zeitpunkten neu erzeugt, zum Beispiel pro Saison, und nie, während dort gespielt wird. Städte bleiben bestehen. Figuren, die draußen ausgeloggt sind, wachen danach in der Stadt auf. [P für die Regel, V für das Aufwachen in der Stadt]

Wie oft und auf welche Weise neu erzeugt wird, bleibt bewusst für später offen. [P]

Dungeons prüft vor der Freigabe ein automatischer Test: Jeder Raum ist erreichbar, es gibt keine Löcher in der Hülle, und kein Einstieg liegt in einem Monster. [V]

### 4.3 Kampf

**Von Palkuchen gesetzt [P]:** Timing und Ausweichen, Kombos, mehrere Waffen, ein bis zwei Fähigkeiten. Fähigkeiten soll man überlegt einsetzen. Wynncraft ist ein Bezugspunkt, seine Umsetzung aber nicht das Ziel.

**Ausarbeitung [V]:**

- **Drei Waffenarten zum Start:** schnell mit kurzer Reichweite, ausgewogen, schwer mit großer Reichweite. Jede hat eine kurze Kombo aus normalen Angriffen.
- **Zwei Fähigkeitsplätze:** ein Platz für Bewegung, ein Platz für Angriff oder Hilfe. Man wechselt sie nur außerhalb des Kampfs.
- **Keine Klickfolgen für Fähigkeiten.** Sie liegen auf vorhandenen Tasten, zum Beispiel Nebenhand-Taste und Schleichen mit Rechtsklick.
- **Ausdauer** begrenzt Ausweichen und Fähigkeiten, damit Dauerdrücken nicht die beste Taktik ist.
- **Großzügige Zeitfenster**, weil ohne Mod jede Reaktion um den Ping verzögert ankommt. Startwert: mindestens 800 ms sichtbare Ankündigung bei jedem gefährlichen Angriff.
- **Alle Regeln laufen auf dem Server.** Eine spätere Mod verbessert nur Eingabe und Darstellung.

### 4.4 Bosse für 2 bis 8 Spieler [V]

1. **Lesbar vor schwer.** Gefährliche Angriffe kündigen sich durch Bewegung, Ton und Bodenmarkierung an.
2. **Kein Angriff tötet eine volle, passend ausgerüstete Figur auf einen Schlag.**
3. **Rollen entstehen aus Waffen und Fähigkeiten.** Es gibt keine Pflichtrolle, damit auch zwei Spieler antreten können.
4. **Leben skaliert mit der Gruppe, Schaden nicht.** Startwert: Leben = Grundwert für zwei × (1 + 0,2 × zusätzliche Spieler). Bei acht Spielern ist das der 2,2-fache Wert. Mehr geht beim Testboss nicht, weil Minecraft höchstens 1024 Leben erlaubt. Für große Gruppen braucht es deshalb später einen weiteren Hebel.
5. **Aufgaben skalieren mit.** Größere Gruppen bekommen mehr Ziele gleichzeitig, nicht nur einen größeren Lebensbalken.
6. **Die Gruppengröße steht beim Start fest.** Fällt jemand aus, sinkt das restliche Bossleben anteilig.
7. **Rückzug ist möglich.** Der Raum hat einen Ausgang, der einige Sekunden Kanalisieren kostet. Der Boss setzt sich danach zurück.
8. **Man darf üben.** Vor dem Boss gibt es kleinere Gegner, die je einen seiner Angriffe zeigen.

**Woran sich das orientiert:** Valheim erhöht laut [einer Spieleseite](https://gamever.io/knowledge-base/stars-and-the-hidden-group-penalty-how-valheim-scales-enemies) pro weiterem Spieler das effektive Leben um 30 %, den Schaden aber nur um 4 %. Monster Hunter: World gab Gruppen von zwei bis vier Spielern zunächst dasselbe Monsterleben. Kämpfe zu zweit wurden dadurch zäh, und nach einem Verbindungsabbruch blieb das hohe Leben bestehen. Das Spiel [bekam deshalb eine eigene Stufe für zwei](https://www.pcgamer.com/monster-hunter-world-is-adding-an-incredibly-exciting-dynamic-difficulty-setting).

### 4.5 Fortschritt

Klassische Level sind gewünscht [P]. Der folgende Aufbau ist ein Vorschlag [V].

| Baustein | Funktion | Grenze |
|---|---|---|
| **Figurenlevel** | Mehr Leben und Punkte für Werte | Höchstlevel hängt an der höchsten offenen Ebene |
| **Vier Werte** | Kraft, Tempo, Zähigkeit, Ausdauer | Pro Level wenige Punkte, in der Stadt neu verteilbar |
| **Waffenübung** | Schaltet Kombos und Varianten für eine Waffenart frei | Steigt nur an Gegnern, die zum eigenen Level passen |
| **Fähigkeiten** | Werden durch Prüfungen und Entdeckungen gelernt | Nur zwei gleichzeitig ausgerüstet |
| **Ausrüstung** | Verändert Spielweise und gibt mäßige Werte | Gehört zur Figur |

**Warum diese Mischung:**

- Ein Level ist sofort verständlich, und jeder kann einschätzen, ob ein Gebiet zu gefährlich ist. Bei Permadeath ist das wichtig.
- Reine Übungssysteme verleiten dazu, leichte Handlungen endlos zu wiederholen. [Raph Koster](https://www.raphkoster.com/?p=592) empfiehlt, Fortschritt an echte Herausforderung zu binden und Lernen von gleichzeitigem Ausrüsten zu trennen. Beides steckt in der Tabelle.
- Das Höchstlevel pro Ebene verhindert, dass man einen Boss durch langes Sammeln trivial macht.
- Können zählt mehr als Werte. Startziel: Eine Figur auf Höchstlevel hat höchstens doppelt so viel Leben und Schaden wie eine, die gerade für den Boss bereit ist.

**Aufholen nach dem Tod [V]:** Je schneller man wieder mitspielen kann, desto eher bleibt Permadeath fair. Realm of the Mad God, ein Onlinespiel mit Permadeath, warb damit, das [Höchstlevel in 30 Minuten](https://edery.org/2012/02/bucking-convention-with-rotmg/) zu erreichen. Das ist für diese Welt zu kurz, die Richtung passt aber. Startziele:

- Erste Figur bis zur Bossreife von Ebene 1: 4 bis 6 Stunden
- Neue Figur nach einem Tod bis zum selben Punkt: höchstens 2 bis 3 Stunden
- Bereits offene Ebenen geben neuen Figuren schneller Erfahrung.

**Ebenen freischalten:** Der erste Sieg über einen Boss öffnet das nächste Tor für alle [V]. Offene Ebenen bleiben auch nach dem Tod einzelner Figuren für alle offen [P].

### 4.6 Begrenzte Ressourcen

Ressourcen sollen grundsätzlich begrenzt sein. Wie das im Spiel funktioniert, ist noch offen. [P]

**Vorschlag [V]:** Knapp ist nur, was besonders ist. Was man zum Überleben und für den Bosskampf braucht, bleibt immer erreichbar.

| Art | Verhalten |
|---|---|
| **Grundbedarf**, etwa Nahrung, Heilung und einfache Ausrüstung | Jede Figur hat ihre eigenen Fundstellen, die regelmäßig nachwachsen. Niemand kann sie anderen wegnehmen. |
| **Seltenes Material** | Gemeinsamer Vorrat pro Ebene. Es wächst langsam und an wechselnden Orten nach, das belohnt Erkunden. |
| **Einzelstücke** | Nur wenige Exemplare gleichzeitig in der ganzen Welt. |

Stirbt eine Figur, kehren ihre seltenen Materialien und Einzelstücke nach und nach als Funde in die Welt zurück. So verschwindet nichts für immer, neue Figuren finden keine leergeräumten Gebiete vor, und Permadeath hält den Kreislauf in Gang.

**Absicherung:** Ein Teil des seltenen Vorrats ist für Figuren reserviert, die auf dieser Ebene noch nichts davon gefunden haben. Die Menge richtet sich nach den aktiven Spielern der letzten Tage, damit es mit 3 und mit 20 Spielern passt.

### 4.7 Permadeath

**Grundregel [P]:** Wer stirbt, verliert alles. Es ist erst einmal so geplant und darf nach Spieltests geändert werden.

| Bleibt | Geht verloren |
|---|---|
| Für alle geöffnete Ebenen [P] | Figur, Level und Ausrüstung [P] |
| Konto, Freunde, Einstellungen [V] | Werte, Waffenübung, Fähigkeiten [V] |
| | Inventar, Geld und Lager der Figur [P] |

**Hilfen, damit man nicht stirbt [V]:**

- Gebiete zeigen ihre Gefahr deutlich an, und starke Gegner stehen nie unangekündigt am Weg.
- Monster verfolgen nur bis zu einer Grenze.
- Jede Figur hat eine Flucht zum letzten Tor. Sie braucht einige Sekunden ohne Treffer.
- In Gruppen geht man zuerst zu Boden und kann 15 Sekunden lang aufgehoben werden, einmal pro Kampf.
- Beim Betreten eines Bossraums muss jeder die Gefahr bestätigen.

**Technische Sonderfälle:**

| Fall | Regel | Status |
|---|---|---|
| Verbindung bricht im Kampf ab | Figur bleibt kurz im Kampf stehen. Startwert: 10 Sekunden. Ein Tod in dieser Zeit zählt. | [P], Dauer [V] |
| Verbindung bricht außerhalb des Kampfs ab | Figur verschwindet sofort. | [V] |
| Rückkehr nach Abbruch im Bosskampf | Wiedereinstieg innerhalb von 60 Sekunden. Danach ist man aus dem Kampf. | [V] |
| Server stürzt ab | Tode durch den Absturz zählen nicht. Figuren kehren zum letzten sicheren Stand zurück. | [P] |
| Server hat nachweisbar Lag | Tod wird zurückgesetzt. Startwert: mittlere Zeit pro Tick über 100 ms in den letzten 5 Sekunden. | [P], Grenze [V] |
| Nur die Leitung des Spielers hat Lag | Tod zählt. Der Server kann die Ursache nicht sicher prüfen. | [V] |
| Abbruch während des Portalwechsels | Figur ist unverwundbar, bis der Zielserver sie übernommen hat. | [V] |
| Sturz in den Nebel am Rand der Welt oder zu weit aufs Meer geschwommen | Kein Tod. Die Figur kommt am letzten sicheren Ufer heraus, verliert einen Teil ihres Lebens und behält mindestens ein Herz (siehe 4.2). | [P] |
| Programmfehler tötet Figur | Einzelfallprüfung anhand des Todesprotokolls. | [V] |

**Vergleich:** Blizzard stellte in WoW Classic Hardcore verlorene Figuren in der Regel nicht wieder her. Nach Angriffen auf die Server [machte die Firma 2025 eine Ausnahme](https://blizzardwatch.com/2025/03/25/wow-classic-hardcore-will-restoring-characters-lost-ddos-attacks). Tode durch Abbrüche, Lagspitzen oder Fehler blieben dort endgültig. Unsere Regel ist also bewusst großzügiger, und dafür muss der Server Lag und Abstürze sauber aufzeichnen.

### 4.8 Leben in den Städten

**Wunsch [P]:** Städte sollen lebendig wirken, mit NPCs, die sich wie Bewohner verhalten, sofern das sparsam geht. **Ergebnis:** Es geht. Weg, erste Fassung und Zeitpunkt sind bestätigt (24.12.2026: „NPCs passen so“) [P], Einzelheiten der Umsetzung bleiben Vorschläge [V].

**Gewählter Weg [P]:** Bewohner sind „Mannequins“, die Spielerfiguren ohne Spieler aus Minecraft. Ein Plugin führt sie auf vorberechneten Wegen durch einen festen Tagesablauf. Ihr Ort ergibt sich nur aus der Uhrzeit. Deshalb brauchen sie keine Wegsuche, und bewegt werden nur Bewohner, in deren Nähe jemand ist.

**Gemessen am 24.12.2026** in der Cloud mit 20 stehenden Bots, alle NPCs auf einer flachen Fläche von 90 × 90 Blöcken, je 30 Sekunden:

| Bauart | 100 NPCs, Zeit pro Tick | 300 NPCs, Zeit pro Tick | Einschätzung |
|---|---|---|---|
| Zum Vergleich: keine NPCs | 2,1 ms | | |
| Normale Dorfbewohner mit eigener KI | 16,3 ms | 43,4 ms | Zu teuer, und ihr Verhalten lässt sich kaum lenken |
| Mobs, die das Plugin mit Wegsuche schickt | 4,1 ms | 8,2 ms | Möglich, aber nur mit Mob-Aussehen |
| **Mannequins auf festen Wegen** | **2,7 ms** | **3,9 ms** | **Gewählt** |
| Nur Pakete an nahe Spieler | 2,0 ms | 2,1 ms | Am sparsamsten, aber Aussehen und Ausrüstung müsste man selbst als Rohdaten bauen. Reserve, falls es eng wird. |

Mannequins kosteten mit 100 NPCs etwa 0,2 Prozessorkerne zusätzlich, der RAM änderte sich kaum. Diese Zahlen vergleichen nur die Bauarten miteinander. Auf dem vServer ist noch nichts gemessen, auch nicht zusammen mit Kämpfen und echter Stadt.

**Gezeigt mit dem echten Client:** Mannequins laufen mit Gehbewegung durch die Stadtskizze, bleiben stehen und tragen Namen. Neun verschiedene Figuren bringt Minecraft mit, eigene Kleidung geht über das Resource Pack. Ein Rechtsklick kommt beim Plugin an.

**Erste Fassung [P],** am Ende von Etappe 4:

- 20 bis 40 Bewohner mit Namen und einem Beruf, der zu ihrem Ort passt
- Tagesablauf aus Arbeitsplatz, Weg, Treffpunkt und Zuhause. Weil die Sonne stillsteht, geben die Glocken des Leuchtturms den Takt vor.
- Begegnen sich zwei, bleiben sie kurz stehen, schauen sich an und grüßen.
- Auf Rechtsklick antworten sie mit ein bis drei Sätzen, passend zu Ort und Neuigkeiten von der Front.
- Sie sind unverwundbar und versperren niemandem den Weg.

**Später [V]:** Aufträge, längere Gespräche und Bewohner, die sich an einzelne Spieler erinnern.

## 5. Technischer Entwurf

```
Minecraft-Client
      |
   Proxy  ---- gemeinsamer Dienst: Chat, Gruppen, Freischaltungen
   /    \                    |
Ebene 1  Ebene 2  -----  Datenbank: Figuren, Inventar, Todesprotokoll
```

Technische Grundlage ist die [Technik-Recherche](https://claude.ai/artifact/YGU7YWGC6UC8XHP4g4NbBQ). Alles in diesem Abschnitt ist [V], sofern nichts anderes dabeisteht.

- **Portalwechsel:** Der Proxy hält die Verbindung. Ein Lichteffekt am Tor verdeckt den Moment.
- **Nur ein Server besitzt eine Figur.** Der Zielserver lädt sie erst, wenn der alte Server gespeichert und sie freigegeben hat. So entstehen keine doppelten Gegenstände.
- **Tod ist ein Datenbankvorgang.** Er wird erst endgültig, wenn er mit Ursache, Tickzeiten, Ping und letzten Treffern gespeichert ist.
- **Sichere Stände:** Gespeichert wird beim Betreten einer Stadt, beim Portalwechsel, vor einem Boss und regelmäßig außerhalb des Kampfs. Handel wird auf beiden Seiten gemeinsam gespeichert, damit ein Zurücksetzen nichts verdoppelt.
- **Welt ist schreibgeschützt.** Veränderliches wie Truhen liegt in der Datenbank.
- **Landschaftsgenerator läuft außerhalb des Servers.** Er bleibt dadurch auch bei einem Wechsel der Serverbasis nutzbar.
- **Animierte Modelle nur für Bosse und wenige besondere Figuren.** Jeder Körperteil ist eine eigene Entity und kostet Leistung pro Zuschauer. Normale Gegner nutzen vorhandene Minecraft-Mobs mit Texturen und Ausrüstung.
- **Nur der Proxy ist aus dem Internet erreichbar.**

### Teststrategie

Palkuchen will nicht nach jedem Schritt im Spiel testen, sondern nur große Zwischenziele ausführlich. [P] Der Aufbau dafür ist ein Vorschlag und noch nicht ausprobiert. [V]

| Stufe | Was läuft automatisch | Wann |
|---|---|---|
| **1. Spielregeln ohne Server** | Schaden, Level, Zeitfenster, Bossphasen, Ressourcen und Todesregeln als eigene Rust-Bibliothek mit normalen Tests | Nach jeder Änderung, dauert Sekunden |
| **2. Bots auf dem echten Server** | Beitreten, laufen, kämpfen, ausweichen, sterben, Portal nutzen, Verbindung verlieren, Last erzeugen | Nach jeder fertigen Funktion |
| **3. Echter Client mit Screenshots** | Portal, Oberfläche, Texturen, Bossankündigungen und feste Aussichtspunkte | Vor jeder Übergabe an Palkuchen |
| **4. Palkuchen spielt** | Kampfgefühl, Spaß, Schönheit, Klang, Verständlichkeit | Einmal am Ende einer Etappe |

**Regeln:**

- Palkuchen bekommt eine Etappe erst zum Testen, wenn alle automatischen Tests bestanden sind. Dazu gibt es eine kurze Checkliste und die Screenshots.
- Jeder Fehler, den Palkuchen im Spiel findet, bekommt nach Möglichkeit einen automatischen Test.
- Tests werden aus dieser Spec abgeleitet. Bei wichtigen Regeln wird die Regel einmal absichtlich ausgeschaltet, und der Test muss dann fehlschlagen. So fallen Tests auf, die nichts prüfen.
- Bots melden sich ohne Minecraft-Konto an. Das ist nur in einer abgeschotteten Testumgebung erlaubt, nie auf dem öffentlichen Server.

**Was Automatik nicht kann:** Ein Bot merkt, ob ein Ausweichen funktioniert, aber nicht, ob es sich gut anfühlt. Screenshots zeigen fehlende Texturen, ersetzen aber kein Urteil über einen Sonnenuntergang.

**Stand der Werkzeuge am 23.12.2026, nachgelesen und nicht getestet:**

| Werkzeug | Minecraft-Version | Einschätzung |
|---|---|---|
| [Azalea](https://github.com/azalea-rs/azalea) (Rust) | 26.4 im Release 0.17.0 vom 12.12.2026, 26.4.1 in der Entwicklung | **Empfehlung für Bots.** Passt zu Pumpkin 0.3.0 und kann laufen, Wege finden und angreifen. Breaking Changes sind angekündigt. |
| [Mineflayer](https://github.com/PrismarineJS/mineflayer) (JavaScript) | Getestet bis 26.1 | Für 26.4 derzeit nicht passend. |
| [BotMark](https://github.com/Pumpkin-MC/BotMark) (Pumpkin-Projekt) | 26.3 | Für einfache Verbindungslast gedacht, kein Ersatz für kämpfende Bots. |
| [Fabric Client Game Tests](https://docs.fabricmc.net/develop/automatic-testing) (Java) | Für 26.4 vorhanden | **Empfehlung für Screenshots.** Steuert einen echten Client mit Tasten und Maus. Fabric lässt solche Tests selbst [automatisch auf einem Server laufen](https://github.com/FabricMC/fabric-docs/blob/main/.github/workflows/build.yaml). |

**Offener Punkt bei Fabric:** Fertige Funktionen gibt es für Einzelspielerwelten und einen von Fabric selbst gestarteten Server. Die Verbindung zu unserem Proxy müsste der Test selbst auslösen. Die Schnittstelle bietet Zugriff auf den Client, es sieht also machbar aus, muss aber in Etappe 1 gezeigt werden.

### Zielhardware

Der vorhandene vServer hat 4 Kerne mit etwa 4 GHz und etwa 8 GB RAM. Die Werte sind aus dem Gedächtnis genannt [P]. Bis zum Lasttest plant die Spec damit [A]. Dort werden das genaue Modell, der Arbeitsspeicher und die tatsächlich verfügbare Rechenzeit ausgelesen, weil sich vServer ihre Kerne oft mit anderen teilen.

### Speicherbudget für 8 GB [V]

| Teil | Höchstens |
|---|---|
| Betriebssystem | 1,0 GB |
| Proxy | 0,75 GB |
| Datenbank und gemeinsamer Dienst | 0,75 GB |
| Zwei Ebenen, je 1,75 GB | 3,5 GB |
| Reserve | 2,0 GB |

Das ist eine Vorgabe und keine Messung. In einem fremden Test brauchte Pumpkin mit acht aktiven Bots im Mittel [1.440 MiB](https://github.com/Conman1533/mc-gameplay-bench). Der Spielraum pro Ebene ist also knapp.

## 6. Entscheidungen

| Nr. | Entscheidung | Status | Begründung |
|---|---|---|---|
| E1 | **SAO-Gefühl mit eigenen Entwürfen.** Übernommen werden Wirkung und Genre-Ideen: Ebenen, große Startstadt, Gruppenbosse, Frontlinie und Permadeath. Welt, Orte, Figuren, Bosse, Skill-Namen, Werte, Optik und Musik sind eigene Entwürfe. Namen, Orte und Bosse der Serie werden nicht verwendet, auch nicht umbenannt oder leicht verändert. | Richtung SAO und keine 1:1-Kopie [P]. Eigene Gegenstücke statt Aincrad, Stadt der Anfänge und Serienbossen [V], **weicht von Palkuchens Wunsch ab** | Das Spiel soll veröffentlicht werden können, ohne an fremden Rechten zu hängen. Bekannte Bosse wären für Fans außerdem schon gelöst, eigene bleiben eine Entdeckung. |
| E2 | **Rust-Server als Basis.** | [P] | Wenig Hardwarebedarf und Skalierbarkeit. |
| E3 | **Pumpkin, Version fest gewählt.** | [P] für Pumpkin, [V] für die feste Version | Laut Recherche das einzige verglichene Rust-Projekt mit aktueller Minecraft-Version, Plugins, Mob-KI und Proxy-Anbindung. Es ist noch vor Version 1.0, und seine Plugin-API hat zuletzt gebrochen. |
| E4 | **Plan B ist Minestom (Java).** | [P] | Auf eigene Spielmechanik ausgelegt. Palkuchen beherrscht Java fließend und hat schon damit gearbeitet. Es widerspricht aber E2, deshalb entscheidet Palkuchen nach Etappe 1. |
| E5 | **Ein Server pro Ebene.** | [P] | Klare Grenze, weil niemand über sie hinweg sehen oder kämpfen muss. |
| E6 | **Portale statt Treppe.** | [P] | Ein Schnitt ist dort natürlich und technisch viel leichter. Ein Ladebildschirm bis 3 Sekunden ist vorerst in Ordnung, Ziel bleibt ein Wechsel ohne. |
| E7 | **Velocity als Proxy.** | [V] | Unterstützt die aktuelle Minecraft-Version, und Pumpkin kennt sein Anmeldeverfahren. Es läuft mit Java und kostet daher etwas mehr RAM. |
| E8 | **Zuerst normaler Client, Mod später.** | [P] | Niedrige Hürde für Mitspieler. |
| E9 | **Landschaft prozedural und gespeichert, Städte gezielt gebaut, Dungeons aus fertigen Räumen.** | [P] | Verbindet Größe mit Qualität und erlaubt spätere Neugenerierung. |
| E10 | **Permadeath mit Rücksetzung bei Serverfehlern.** Figur, Level und Ausrüstung sind weg, offene Ebenen bleiben. | [P] | Tod soll zählen, aber nur, wenn das Spiel fair war. |
| E11 | **Level plus Waffenübung mit Höchstlevel pro Ebene.** | [V] | Siehe 4.5. |
| E12 | **Landschaft ändert sich nur zu festen Zeitpunkten, nie im laufenden Spiel. Städte bleiben.** | [P] | Niemand verliert durch eine Neugenerierung seine Figur, und Städte bleiben vertraute Orte. |
| E13 | **Vorhandener vServer ist die Messlatte.** Entwickelt wird auf dem Linux-PC und der Windows-Workstation. | [P] | Beide Rechner sind mindestens doppelt so stark. Ein Test nur dort sagt also wenig aus. |
| E14 | **Kein Verkauf von Spielvorteilen.** | [V] | Mojangs [Nutzungsrichtlinien](https://www.minecraft.net/en-us/usage-guidelines) erlauben unter anderem gleichen Eintritt für alle, Spenden und Kosmetik außer Umhängen. „Minecraft“ darf nicht der prägende Teil des Namens sein, und ein Hinweis auf den inoffiziellen Status ist Pflicht. |
| E15 | **Automatisch testen, Palkuchen prüft nur Etappenziele.** Spielregeln liegen getrennt vom Server. | [P] für das Ziel, [V] für den Aufbau | Spart ständiges Testen im Spiel. Die getrennten Regeln bleiben außerdem in Rust nutzbar, falls sich Pumpkin ändert. Bei einem Wechsel zu Minestom müsste man sie anbinden oder übertragen. |
| E16 | **Parallel arbeiten, wo Aufgaben wirklich getrennt sind.** Höchstens drei Arbeitsstränge gleichzeitig, einer führt zusammen. | [P] für das Interesse, [V] für den Aufbau | Siehe Abschnitt 9. |
| E17 | **Stadtbewohner als Mannequins auf festen Wegen, ohne eigene KI.** | [P] | In der Messung rund ein Zwanzigstel der Zusatzlast normaler Dorfbewohner (siehe 4.8). |

## 7. Offene Fragen

### Für Palkuchen

| Nr. | Frage | Vorschlag | Nötig bis |
|---|---|---|---|
| F4 | Wie werden Ressourcen begrenzt? | Grundbedarf pro Figur, Seltenes gemeinsam knapp, Rückkehr in die Welt nach dem Tod (siehe 4.6) | Etappe 4 |
| F8 | Wie oft und wie wird die Landschaft neu erzeugt? | Erst entscheiden, wenn Ebene 1 bespielt ist | Nach Etappe 5 |
| F9 | Passen auch die Namen, die beiden Bosse, die Geschichte vom langen Abend und der Titel? (Rest aus F7) | Als Arbeitsstand behalten | Etappe 4 |

**Schon beantwortet [P]:** Pumpkin ist als Basis in Ordnung (E3), Minestom als Plan B (E4), und am Portal ist ein kurzer Ladebildschirm erlaubt (E6). Die Bilder der [Musterlandschaft](../etappe4/landscape/README.md) treffen das gewünschte Weltgefühl (F7, 24.12.2026: „Bilder passen so“). Das gilt für Landschaft, Abendlicht und die Richtung der Stadtskizze, wie sie auf den Bildern zu sehen sind. Beim Tod sind auch Geld und Lager weg (F5), und in der Welt kann man nichts bauen oder abbauen (F6).

### Nur durch Tests zu klären

| Nr. | Frage | Etappe |
|---|---|---|
| T1 | Klappt der Wechsel zwischen zwei Pumpkin-Servern ohne Ladebildschirm? | 1 |
| T2 | Schafft der vServer 20 Spieler mit vielen kämpfenden Monstern? Für keinen Rust-Server wurde dazu eine Messung gefunden. | 1 |
| T3 | Reicht die Plugin-API für eigene Gegner mit eigener KI, oder muss man den Server selbst ändern? | 1 |
| T4 | Lassen sich gebaute Welten fehlerfrei übernehmen? | 1 |
| T5 | Können Bots und ein automatisch gesteuerter Client über den Proxy auf Pumpkin spielen? | 1 |
| T6 | Fühlt sich Ausweichen bei 50 bis 100 ms Ping ohne Mod gut an? | 3 |
| T7 | Macht Permadeath das Erkunden spannender, oder trauen sich Spieler nicht mehr hinaus? | 5 |

## 8. Etappen

Jede Etappe endet mit einem prüfbaren Ergebnis. **Automatisch** heißt: Claude baut die Prüfung und führt sie aus. **Palkuchen prüft** erst, wenn dieser Teil bestanden ist. Termine gibt es bewusst nicht, weil die verfügbaren Stunden offen sind.

### Etappe 1: Trägt die Technik?

Die riskantesten Fragen kommen zuerst, ohne schöne Welt und ohne Spielinhalt.

**Gebaut wird:** Zwei leere Pumpkin-Ebenen hinter einem Proxy, ein Portal, ein eigener Testgegner und das Testgerüst mit Bots und Testclient.

**Automatisch:**

- [ ] **Testgerüst:** Ein Bot tritt über den Proxy bei, läuft, greift an, stirbt und nutzt das Portal. Ein einziger Befehl startet Server, Test und Bericht.
- [ ] **Testclient:** Ein echter Client verbindet sich mit dem Proxy und speichert Screenshots vor, während und nach dem Portalwechsel.
- [ ] **Portal, Pflicht:** 100 Wechsel hintereinander klappen ohne Trennung, ohne verlorene oder doppelte Gegenstände und in höchstens 3 Sekunden.
- [ ] **Portal, Wunsch:** Dabei erscheint kein Ladebildschirm.
- [ ] **Zielhardware:** CPU-Modell, Kerne, RAM und verfügbare Rechenzeit des vServers sind ausgelesen und hier eingetragen.
- [ ] **Last auf dem vServer:** 20 Bots, 10 pro Ebene, laufen umher und kämpfen 2 Stunden lang gegen 100 aktive Monster pro Ebene. Die Bots laufen auf einem anderen Rechner.
  - Zeit pro Tick: im Mittel höchstens 25 ms, in 99 % der Ticks höchstens 50 ms
  - RAM aller Teile zusammen: höchstens 6 GB und am Ende nicht weiter steigend
- [ ] **Eigener Gegner:** Er kündigt einen Angriff an und trifft eine Fläche. Ein ausweichender Bot bleibt unverletzt, ein stehender wird getroffen.
- [ ] **Weltimport:** Eine gebaute Testkarte wird Block für Block mit dem Original verglichen, ohne Abweichung.

**Palkuchen prüft, etwa 15 Minuten:**

- [ ] Der Portalwechsel wirkt mit normalem Client wie Teil des Spiels.
- [ ] Der Wechsel klappt auch, wenn eine Ebene auf dem Linux-PC und die andere auf der Windows-Workstation läuft.

Klappt der Testclient nicht, ist das kein Grund zum Abbruch. Dann bleiben die Bots, und Palkuchen prüft die Darstellung selbst.

**Danach entscheidet Palkuchen:**

| Ergebnis | Vorschlag |
|---|---|
| Alle Pflichtpunkte erfüllt | Weiter mit Pumpkin |
| Nur der Portalwunsch fehlt | Weiter mit kurzem Ladebildschirm (E6) |
| Portal, Gegner oder Import scheitert an Pumpkin | Dieselben Tests mit Minestom |
| Last scheitert | Ursache messen, einmal gezielt verbessern, dann mit Minestom vergleichen |
| Beide Basen scheitern auf dem vServer | Projekt beenden |

### Etappe 2: Figuren sicher speichern und sterben lassen

**Gebaut wird:** Datenbank, Figuren, gemeinsamer Chat, Gruppen, Permadeath und Todesprotokoll.

**Automatisch,** bestanden am 24.12.2026 mit Bots in der Cloud ([Ergebnisse](../etappe2/README.md)):

- [x] Zwei Bots auf verschiedenen Ebenen chatten und bleiben beim Wechsel in ihrer Gruppe.
- [x] Ein normaler Tod löscht die Figur, und das Konto kann sofort eine neue erstellen.
- [x] Der Server wird 50-mal zu zufälligen Zeiten hart beendet, auch im Kampf, beim Handel und beim Portalwechsel. Keine Figur stirbt dadurch, und kein Gegenstand fehlt oder ist doppelt, gemessen am letzten sicheren Stand. Handel gibt es noch nicht, geprüft ist das Übergeben über den Boden.
- [x] Künstlich erzeugter Serverlag führt zur Rücksetzung, künstlicher Lag beim Spieler nicht.
- [x] Nach einem Verbindungsabbruch im Kampf bleibt die Figur genau so lange stehen wie festgelegt.

**Palkuchen prüft, etwa 15 Minuten,** bestanden am 24.12.2026:

- [x] Einmal sterben und neu anfangen. Es ist klar, warum man gestorben ist und was verloren ging.

### Etappe 3: Kampf, der Spaß macht

**Gebaut wird:** Drei Waffen, zwei Fähigkeiten, drei normale Gegner und ein Testboss in einem schlichten Raum. Permadeath ist hier abgeschaltet, damit man schnell testen kann.

**Automatisch:**

- [ ] Ein einfacher Bot, der ausweicht, besiegt die drei Anfängergegner allein. Ein Bot, der nur stehen bleibt und zuschlägt, verliert gegen den Testboss.
- [ ] Der Testboss läuft mit 2, 4 und 8 Bots fehlerfrei durch alle Phasen, auch wenn unterwegs jemand ausfällt.
- [ ] Bei künstlichen 100 ms Ping war jeder gefährliche Treffer mindestens 800 ms vorher angekündigt.

**Palkuchen prüft, ein Spieleabend mit Freunden:**

- [ ] Ein neuer Spieler besiegt die Anfängergegner allein.
- [ ] Der Testboss ist mit mindestens zwei echten Spielern schaffbar und fühlt sich fair an.
- [ ] Die Mitspieler wollen freiwillig noch eine Runde.

**Stand 25.12.2026:** Palkuchen hat Waffen, Gegner, Fähigkeiten und Testboss allein durchgespielt, alles hat geklappt [P]. Der erste Kampf mit zwei echten Spielern auf dem vServer lief ohne Ruckeln. Er war schaffbar, aber „ein bisschen zu einfach“, und eine Anzeige der Phasen fehlte [P]. Beides ist nachgezogen: Der Boss zeigt seine Phase und ist zu zweit etwas schwerer. Ob es jetzt passt, zeigt der nächste Kampf.

**Späterer Feinschliff:** Die Schwierigkeit wird irgendwann noch einmal insgesamt angepasst [P], am besten mit Eindrücken aus weiteren Kämpfen in der Gruppe [V].

Diese Etappe braucht am meisten eigenes Spielen, weil Kampfgefühl nicht automatisch messbar ist. Zwischendurch reichen kurze Proben, wenn sich etwas Grundlegendes ändert.

### Etappe 4: Eine Ebene, in die man sich verlieben kann

**Zwischenstand 26.12.2026:** Portal, Permadeath und Kampf laufen auf einem [gemeinsamen Testserver](../etappe4/testserver/README.md) zusammen [P]. Man beginnt in Fährlicht und kämpft hinter dem Landtor in der Musterlandschaft, die bis zur echten Ebene 2 einspringt [V].

**Gebaut wird:** Ebene 1, das Schleusenland, mit Landschaft, Fährlicht, Dungeon, Grundel als Boss, Fortschritt, Ressourcen und eigenem Klang. Zum Schluss kommt die erste Fassung der Stadtbewohner (siehe 4.8) [P]. Wird es zu viel, rückt sie hinter Etappe 5.

**Automatisch:**

- [ ] Derselbe Startwert erzeugt immer dieselbe Landschaft, und ein anderer eine neue, in der Bots alle wichtigen Orte erreichen.
- [ ] 100 automatisch erzeugte Dungeons bestehen den Prüflauf.
- [ ] In einer Simulation mit 20 Figuren, die alles einsammeln, findet eine neue Figur trotzdem ihren Grundbedarf und mindestens ein seltenes Material.
- [ ] Der Lasttest aus Etappe 1 besteht auch mit der echten Ebene und mit den Stadtbewohnern, sobald es sie gibt.
- [ ] Screenshots fester Aussichtspunkte zeigen keine Löcher, schwebenden Teile oder fehlenden Texturen.

**Palkuchen prüft, mit Testspielern:**

- [ ] Sie erkunden 60 Minuten ohne Anleitung und nennen von sich aus mindestens drei Orte, die ihnen gefallen haben.
- [ ] Neue Spieler bleiben von sich aus mindestens 10 Minuten in Fährlicht, bevor sie hinausgehen.
- [ ] Ohne Nachfrage nach SAO beschreibt mindestens ein Kenner der Serie, dass es sich in diese Richtung anfühlt.
- [ ] Eine neue Figur erreicht die Bossreife in 4 bis 6 Stunden.

### Etappe 5: Zwei Ebenen, ein Spiel

Das ist der **erste große Erfolg** aus Abschnitt 1.

**Gebaut wird:** Ebene 2, die Glockenhöhen, mit dem Glockenhirten und die Freischaltung durch den Boss.

**Automatisch:**

- [ ] Beide Ebenen laufen als getrennte Server auf dem vServer und bestehen dort den Lasttest.
- [ ] Der erste Bosssieg öffnet Ebene 2 für alle, auch nach einem Neustart.
- [ ] Das Öffnen läuft mit 20 Bots am selben Ort innerhalb der Grenzwerte aus Etappe 1.
- [ ] Alle Tests aus den Etappen 1 bis 4 bestehen weiterhin.

**Palkuchen prüft, drei Spieleabende mit ein bis zwei Freunden:**

- [ ] Mit normalem Client und aktivem Permadeath werden beide Ebenen gleichzeitig bespielt.
- [ ] Das Öffnen von Ebene 2 fühlt sich wie ein gemeinsames Ereignis an.
- [ ] Auf Nachfrage hat kein Mitspieler bemerkt, dass es zwei Server sind.
- [ ] Kein Tod musste wegen eines unerkannten Serverfehlers von Hand zurückgesetzt werden.

### Etappe 6: Geschlossener Test mit 20 Spielern

**Automatisch:**

- [ ] Sicherung und Wiederherstellung der Datenbank wurden einmal vollständig geübt.
- [ ] Während des Tests werden Zeit pro Tick, RAM und Todesursachen aufgezeichnet. Die [Überwachung](../monitor/README.md) misst sie schon, behält Tickzeiten und RAM aber nur bis zu ihrem Neustart, höchstens einen Tag. Die Grenzwerte aus Etappe 1 halten.

**Palkuchen prüft:**

- [ ] Bis zu 20 echte Spieler sind 2 Stunden gleichzeitig online.
- [ ] Es gibt eine Entscheidung mit Begründung zu Permadeath, Client-Mod und Veröffentlichung.

**Danach** folgen in eigener Planung weitere Ebenen, die Mod und der Betrieb auf mehreren Rechnern.

## 9. Paralleles Arbeiten

Mehrere Claude-Threads können gleichzeitig recherchieren, entwickeln und testen. Das Interesse daran kommt von Palkuchen [P], der Aufbau ist ein Vorschlag [V].

### 9.1 Was man erwarten kann

**Parallelität lohnt sich bei wirklich getrennten Aufgaben und kostet sonst vor allem mehr.**

- [Anthropic](https://claude.com/blog/building-multi-agent-systems-when-and-how-to-use-them) nennt für mehrere Agenten typischerweise den 3- bis 10-fachen Tokenverbrauch. Empfohlen wird, nach Themengebiet zu trennen und nicht nach Rollen wie Planer, Programmierer und Tester. Ein eigener Prüfer funktioniert dagegen gut.
- Eine [Studie zu parallelen Agenten beim Programmieren](https://arxiv.org/pdf/2611.33893) fand bei zufällig gewählten Aufgaben nur 1,2 bis 4,7 Punkte Vorteil bei etwa dreifachen Kosten. Bei schweren Aufgaben war der Vorteil größer. Schneller fertig war die parallele Variante meist nicht.

Diese Zahlen stammen aus anderen Projekten. Ob es sich hier lohnt, messen wir selbst (siehe 9.6).

### 9.2 Was je Etappe gleichzeitig laufen kann

| Etappe | Gleichzeitig möglich | Muss nacheinander passieren |
|---|---|---|
| **1 Technik** | Zuerst A: Portalwechsel und B: Testbots. Danach C: eigener Gegner und D: Weltimport. | Versionen vor allem anderen. Automatischer Portaltest, sobald A und B stehen. Lasttest zuletzt, wenn auch C steht. |
| **2 Daten und Tod** | A: Chat und Gruppen. B: Absturz- und Lagtests vorbereiten. | Datenmodell zuerst. Speichern, Übergabe und Permadeath bleiben in einer Hand. |
| **3 Kampf** | A: drei normale Gegner. B: Testboss. C: Kampfbots und Auswertung. | Grundgefühl mit einer Waffe zuerst, dann weitere Waffen. Feinabstimmung immer einzeln. |
| **4 Ebene 1** | A: Landschaftsgenerator. B: Fährlicht. C: Dungeonräume. Danach Boss, Texturen und Musik. | Bildsprache und ein fertiges Musterstück zuerst. Lichtstimmung und Gesamteindruck am Ende gemeinsam. |
| **5 Zwei Ebenen** | A: Landschaft der Glockenhöhen. B: Glockenhirt. C: Freischaltung und Öffnungsereignis. | Gesamttest auf dem vServer. |
| **6 Geschlossener Test** | Auswertung von Leistung, Todesursachen und Rückmeldungen | Der Test selbst und Änderungen am laufenden Server. |

**Etappe 4 eignet sich am besten**, weil Landschaft, Stadt und Räume wenig voneinander wissen müssen. **Etappe 2 eignet sich am wenigsten.**

Recherche für die nächste Etappe kann fast immer nebenher laufen, zum Beispiel zur Plugin-API, während noch am Testgerüst gebaut wird.

### 9.3 Was vorher feststehen muss

| Schnittstelle | Legt fest | Nötig vor |
|---|---|---|
| **S1 Versionen** | Genaue Version von Minecraft, Pumpkin, Proxy, Bots und Testclient | Etappe 1 |
| **S2 Testbericht** | Einheitliche Befehle und ein Ergebnisformat für alle Tests | Zusammenführung von Portal und Testbots |
| **S3 Übergabe** | Welche Daten beim Portalwechsel in welcher Reihenfolge übergeben werden | Etappe 2 |
| **S4 Figurendaten** | Felder, Besitzer und sichere Speicherpunkte | Etappe 2 |
| **S5 Regelbibliothek** | Was der Server hineingibt und welche Ergebnisse zurückkommen | Etappe 3 |
| **S6 Gegner und Bosse** | Beschreibung von Phasen, Angriffen und Ankündigungen | Etappe 3, Teil A und B |
| **S7 Bauteile** | Größe, Eingänge, Blockpalette und Dateiformat für Räume und Orte | Etappe 4 |

Eine Schnittstelle ist fertig, wenn sie schriftlich im Repo steht und ein kleiner Test sie benutzt. Danach ändert sie nur noch, wer zusammenführt.

### 9.4 Wer was macht

- **Arbeitsstränge:** Höchstens drei gleichzeitig. Jeder hat einen eigenen Branch, eigene Ordner und ein prüfbares Ziel.
- **Zusammenführung:** Ein fester Thread übernimmt die Änderungen einzeln nacheinander. Nach jeder laufen die automatischen Tests. Schlägt einer fehl, geht die Änderung zurück an ihren Strang.
- **Unabhängige Prüfung:** Ein eigener Thread prüft das Ergebnis gegen die Spec, ohne an der Umsetzung beteiligt gewesen zu sein.
- **Palkuchen:** Entscheidet bei Zielkonflikten und testet die zusammengeführte Fassung am Ende der Etappe. Niemals drei halbfertige.

### 9.5 Wo es nichts bringt

- **Portalwechsel und Speicherung:** Viele kleine Teile hängen eng zusammen. Mehrere Köpfe erzeugen hier vor allem Widersprüche.
- **Kampfgefühl und Balance:** Wer drei Werte gleichzeitig ändert, weiß nicht mehr, welcher geholfen hat.
- **Einheitlicher Stil:** Mehrere Threads ohne gemeinsames Musterstück bauen mehrere verschiedene Spiele.
- **Lasttests:** Es gibt nur einen vServer. Dort läuft immer genau ein Test, sonst sind die Zahlen wertlos.
- **Kleine Aufgaben:** Absprache und Zusammenführung dauern länger als die Arbeit.
- **Palkuchens Zeit:** Mehr Ergebnisse helfen nicht, wenn alle auf dieselbe Person warten.

### 9.6 Eigenes Experiment

Etappe 1 beginnt mit zwei Strängen, Portalwechsel und Testbots. Eigener Gegner und Weltimport folgen, sobald einer davon fertig ist. Notiert werden:

- Zeit bis zum bestandenen Test
- Verbrauch, soweit er angezeigt wird
- Konflikte und Nacharbeit beim Zusammenführen

Am Ende der Etappe entscheidet Palkuchen, ob und mit wie vielen Strängen es weitergeht. Vorschlag: Wenn mehr als ein Viertel der Änderungen wegen Konflikten nachgearbeitet werden muss, geht es mit weniger Strängen weiter.

**Voraussetzung:** Ein gemeinsames Git-Repository. Bis es feststeht, liegt der Code im Projektordner, und jeder Strang schreibt nur in seinen eigenen Unterordner.

## 10. Größte Risiken

| Risiko | Gegenmaßnahme |
|---|---|
| Der Umfang wächst wie bei früheren Projekten. | Zwei Ebenen bis Etappe 5. Neue Ideen kommen auf eine Liste und nicht in die laufende Etappe. |
| Pumpkin ändert sich oder hat Lücken. | Version festhalten. Spielregeln, Daten und Weltgenerator möglichst unabhängig vom Server halten. |
| Der vServer ist zu schwach. | Lasttest in Etappe 1, danach in jeder Etappe mit echten Inhalten. |
| Testwerkzeuge hängen nach einem Minecraft-Update hinterher. Heute passen Pumpkin und Azalea zusammen, das kann sich ändern. | Server, Bots und Testclient auf dieselbe Version festlegen und nur gemeinsam aktualisieren. |
| Tests bestehen, aber das Spiel macht keinen Spaß. | Palkuchens Spieltest am Etappenende bleibt Pflicht. |
| Permadeath frustriert. | Aufholen beschleunigen, Todesursache zeigen, nach Etappe 6 neu bewerten. |
| Das SAO-Gefühl kommt ohne die bekannten Orte nicht an. | Wirkung nach 4.1 mit echten Spielern prüfen, zuerst an Fährlicht. |
| Parallele Stränge bauen aneinander vorbei. | Schnittstellen zuerst, ein Thread führt zusammen, höchstens drei Stränge. |
| Prozedurale Landschaft wirkt beliebig. | Handgebaute Orte einstreuen und jede Fassung vor der Freigabe ansehen. |
| Viel KI-Code in Rust, das für Palkuchen eher neu ist. | Kleine Bausteine, automatische Tests und verständliche Erklärungen zu wichtigen Stellen. |

## 11. Quellen und Grenzen

- Die technischen Aussagen stützen sich auf die [Technik-Recherche](https://claude.ai/artifact/YGU7YWGC6UC8XHP4g4NbBQ) vom 23.12.2026. Dort sind die Einzelquellen verlinkt. Pumpkins [Projektseite](https://github.com/Pumpkin-MC/Pumpkin) nennt den Stand weiterhin „under heavy development“.
- Die Quellen zu Fortschritt, Permadeath und Bossen sind in Abschnitt 4 verlinkt. Es sind überwiegend Entwickleraussagen und Presseberichte, keine Studien. Die Valheim-Zahlen stammen von einer inoffiziellen Spieleseite.
- Zum Original wurden keine Wikis ausgewertet. Die Recherche zum Weltgefühl betrifft die Wirkung solcher Welten und nicht Inhalte der Serie.
- Mehrere Seiten, auch die Studien, lagen nur als gespeicherte Kopie vor. Sie wurden als Zusammenfassung gelesen und nicht vollständig.
- Die Hinweise zu Rechten und Richtlinien sind keine Rechtsberatung.
