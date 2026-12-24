# Etappe 2: Figurendaten (S4) und Übergabe (S3)

Stand 24.12.2026, Entwurf 2. Verbindlich für alles, was Figuren liest oder ändert.
Der Code dazu liegt in `figures` (Modell und Regeln) und `keeper` (Datenbank und Dienst). Beide kennen Pumpkin nicht.

## Der Grundgedanke

**Jeder Gegenstand liegt zu jedem Zeitpunkt an genau einer Stelle in der Datenbank:** bei einer lebenden Figur, am Boden einer Ebene, in einem Todesprotokoll oder im Erbe eines Kontos.

Damit das auch nach einem Absturz stimmt, speichert eine Ebene nie eine einzelne Figur. Sie speichert immer einen **Stand der ganzen Ebene**: alle ihre Figuren, alle liegenden Gegenstände, alle Tode, Abgänge und Portalwechsel desselben Augenblicks. Der Stand wird in einem Datenbankvorgang ganz oder gar nicht übernommen.

Beispiel: Kim wirft Lou ein Schwert zu. Würde man nur Kim speichern und die Ebene stürzt ab, wäre das Schwert weg. Würde man nur Lou speichern, wäre es doppelt. Beim gemeinsamen Stand liegt es entweder noch bei Kim, am Boden oder schon bei Lou.

## Was eine Figur ausmacht

| Teil | Felder | Wann gespeichert |
|---|---|---|
| **Besitz** | Geld, Erfahrung, gewählter Slot, Inventar mit Rüstung und Nebenhand, Lager, lose Gegenstände (etwa am Mauszeiger) | Bei jedem Stand, auch im Kampf |
| **Körper** | Ort, Leben, Hunger, Effekte | Nur außerhalb des Kampfs, sonst gilt der letzte sichere Körper weiter |

Durch diese Trennung kehrt niemand nach einem Absturz in einen verlorenen Kampf zurück, und trotzdem verdoppelt sich nichts, was im Kampf den Besitzer gewechselt hat.

Gegenstände werden mit allen Eigenschaften als NBT-Baum gespeichert, ohne dass der Dienst sie versteht. Als Lager dient vorerst die Endertruhe.

## Konto, Figur und Leben

- Ein **Konto** ist die Minecraft-UUID. Es bleibt immer.
- Eine **Figur** hat eine eigene Nummer. Ein Konto hat höchstens eine lebende Figur, das erzwingt die Datenbank.
- Gruppen gehören zum Konto und überstehen den Tod.

## Wer eine Figur ändern darf

| Zustand | Bedeutung | Betreten darf |
|---|---|---|
| `Online { level }` | Die Ebene besitzt die Figur | nur diese Ebene |
| `Resting { level }` | Abgemeldet, ruht auf dieser Ebene | nur diese Ebene |
| `Travelling { from, to }` | Im Portal | Start- oder Zielebene, wer zuerst kommt |

- Meldet sich jemand auf der falschen Ebene an, antwortet der Dienst mit `Elsewhere`, und die Ebene schickt den Spieler weiter. Man kommt also immer dort zurück, wo man war.
- Neue Figuren entstehen nur auf der Startebene.
- Jeder Start einer Ebene bekommt eine neue **Sitzungsnummer**. Meldungen eines früheren Laufs werden abgelehnt.

## Wann gespeichert wird

Immer am Ende eines Ticks, weil sich dann auf der Ebene nichts bewegt:

- alle 10 Sekunden,
- bei Ankunft einer Figur, Portalwechsel, Abmelden und Tod.

Stadt und Bossraum kommen als weitere Anlässe dazu, sobald es sie gibt.

## Übergabe beim Portalwechsel

1. Die Figur betritt das Portal. Ebene A friert sie ein und nimmt keine Aktionen mehr an.
2. Am Ende des Ticks speichert A einen Stand mit `Travels { to: B }`. Die Figur gehört jetzt niemandem.
3. Erst nach der Bestätigung bittet A den Proxy, den Spieler mit B zu verbinden.
4. B ruft `Enter` auf, bekommt Besitz und Körper und stellt die Figur vor das Portal.
5. Kommt sie bei B nicht an, holt A sie mit `TurnBack` zurück. Das klappt nur, solange B sie nicht hat.

## Tod

1. Die Ebene prüft beim tödlichen Treffer die Tickzeiten der letzten 5 Sekunden.
2. **Server ist schuld:** Der Tod wird zurückgesetzt. Die Figur behält alles und steht mit vollem Leben am letzten sicheren Ort. Der Fall kommt mit `counted = 0` ins Todesprotokoll.
3. **Sonst zählt er**, aber erst, wenn der Stand mit `Dies` gespeichert ist. Stürzt der Server vorher ab, lebt die Figur.
4. Das Protokoll enthält Ursache, Gegner, Tickzeiten, Ping, die letzten 10 Treffer, den Ort und den ganzen verlorenen Besitz.
5. Das Konto kann sofort eine neue Figur beginnen.

| Einstellung | Startwert | Wo |
|---|---|---|
| Mittlere Tickzeit für „Server ist schuld“ | über 100 ms in 5 s | `LagRules` |
| Einzelner Hänger für „Server ist schuld“ | ab 1 s | `LagRules` |
| Kampf endet nach dem letzten Treffer nach | 10 s | `CombatRules` |
| Figur bleibt nach Verbindungsabbruch im Kampf stehen | 10 s | `CombatRules` |
| Geld beim Tod weg (F5, unbestätigt) | ja | `KEEP_MONEY_ON_DEATH=true` stellt um |
| Lager beim Tod weg (F5, unbestätigt) | ja | `KEEP_STORAGE_ON_DEATH=true` stellt um |

Der einzelne Hänger steht nicht in der Spec. Er ist nötig, weil der Server nach einem Hänger viele Ticks in Millisekunden nachholt und der Mittelwert dann harmlos aussieht.

## Dienst und Datenbank

- **SQLite** in einer Datei, geöffnet nur vom Dienst. Jede Änderung ist auf der Platte, bevor der Dienst antwortet. Für zwei Ebenen reicht das und kostet kaum RAM. Soll es später auf viele Rechner gehen, betrifft der Wechsel nur `keeper`.
- **Verbindung:** TCP, eine JSON-Zeile hin, eine zurück. Ein Server in Java kann dasselbe sprechen.
- Dieselbe Speicherung zweimal zu senden ist harmlos, denn jeder Stand hat eine laufende Nummer.
- Tabellen: `etappe2/keeper/src/schema.sql`. Nachrichten: `etappe2/figures/src/protocol.rs`.

## Was dafür in der Welt gelten muss

Alles, was Gegenstände an einen vierten Ort bringen könnte, ist gesperrt, bis es selbst gespeichert wird: Truhen und andere Behälter, Rahmen, Rüstungsständer, das Handwerksfeld im Inventar, Mobs, die Dinge aufheben. Verschossene Pfeile sind verbraucht. In der Welt kann man nichts bauen oder abbauen (F6, unbestätigt, umstellbar mit `WORLD_LOCKED`).

Liegende Gegenstände nehmen keinen Schaden. Pumpkin trifft mit jedem Rundumhieb eines Schwerts auch Gegenstände am Boden, und nach wenigen Treffern verschwinden sie spurlos. Nach 5 Minuten am Boden verschwinden sie weiterhin, wie in Minecraft üblich.

Bis eine Figur vollständig geladen ist, kann ihr nichts passieren.
