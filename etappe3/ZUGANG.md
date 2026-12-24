# Mit Freunden spielen

Der Server für Freunde lässt nur herein, wer **ein echtes Minecraft-Konto** hat und **eingeladen** ist. Beides prüft der Server selbst, die Freunde brauchen nur ihr normales Minecraft 26.4.

Ohne weitere Angabe ist er nur vom eigenen Rechner aus erreichbar. Nach außen öffnet er sich erst mit `LISTEN=0.0.0.0` oder über einen Tunnel.

## Befehle

Das fertige Paket (`pack.sh` baut es) braucht Linux mit glibc ab 2.38 und die üblichen CA-Zertifikate, sonst nichts. Im Repo liegt dasselbe Skript unter `etappe3/scripts/friends.sh`.

| Befehl | Wirkung |
|---|---|
| `./friends.sh start` | Startet den Server im Hintergrund. `--fresh` beginnt mit einer neuen Welt, die Gästeliste bleibt. |
| `./friends.sh invite NAME...` | Lädt Spieler ein, auch sich selbst. Der Server muss laufen. |
| `./friends.sh uninvite NAME...` | Nimmt die Einladung zurück. Wer gerade spielt, fliegt sofort raus. |
| `./friends.sh guests` | Zeigt die Gästeliste. |
| `./friends.sh status` | Zeigt, ob und wo der Server läuft. |
| `./friends.sh stop` | Speichert und beendet. |

`PORT=25570 ./friends.sh start` nimmt einen anderen Port. Mehr als 2 GB Arbeitsspeicher bekommt der Server nicht, `MEMORY_LIMIT_MB=3000` ändert das. Wird der Speicher des Rechners trotzdem knapp, beendet Linux zuerst diesen Server und nicht die anderen Programme.

Nach einem Neustart des Rechners startet der Server nicht von selbst.

Schlägt eine Einladung fehl, obwohl der Name stimmt, hat Mojang vielleicht gerade zu viele Anfragen bekommen. Kurz warten und wiederholen.

## Erst allein prüfen

    ./friends.sh start
    ./friends.sh invite DEIN_NAME

Dann in Minecraft auf `127.0.0.1` beitreten und `/probe waffen` eingeben. Das zeigt, dass die Prüfung über Mojang funktioniert.

## Wo der Server laufen soll

**Empfohlen: vServer.** Er ist immer erreichbar, verrät nicht die private IP-Adresse und braucht keinen fremden Dienst.

1. Paket hochladen, mit einem normalen Konto entpacken. Als root startet das Skript nicht.
2. Mit `./friends.sh start` noch ohne `LISTEN` starten, alle einladen und wieder stoppen. Erst zum Spielen mit `LISTEN=0.0.0.0 ./friends.sh start` neu starten, die Gästeliste bleibt. **Ohne Firewall ist der Server damit sofort aus dem Internet erreichbar.**
3. Läuft eine Firewall, dort oder in der Oberfläche des Anbieters nur den TCP-Port 25565 öffnen.
4. Die Freunde treten über die Adresse des vServers bei.
5. Danach `./friends.sh stop` und den Port wieder schließen, falls er in Schritt 3 geöffnet wurde.

### Ältere glibc

Mit einer glibc vor 2.38 startet das Programm nicht. Dann eine neuere glibc in einen eigenen Ordner entpacken, `pumpkin` in `pumpkin.bin` umbenennen und an seine Stelle ein Startskript legen, das `pumpkin.bin` per `exec` mit dieser glibc startet. Am System ändert sich nichts.

Ein neues Paket darf dieses Startskript nicht überschreiben. Solange sich die Pumpkin-Version nicht ändert:

    ./friends.sh stop
    tar xzf freunde-linux.tar.gz --exclude='*/pumpkin' -C ORDNER_DARÜBER

Welt und Gästeliste bleiben dabei erhalten.

**Alternative: eigener PC mit Tunnel.** Ein Tunneldienst wie [playit.gg](https://playit.gg/) leitet eine öffentliche Adresse auf `127.0.0.1:25565`. Am Router ändert sich nichts. Den Server dafür ohne `LISTEN` starten. Der PC muss an bleiben, und die Verbindung läuft über einen fremden Dienst.

## Was geschützt ist

| Wer | Was passiert |
|---|---|
| Kein echtes Konto, auch mit dem Namen eines Gastes | abgewiesen |
| Echtes Konto ohne Einladung | abgewiesen |
| Mojang nicht erreichbar | niemand kommt herein |
| Gast | darf spielen und `/probe` nutzen, aber keine Serverbefehle |

Niemand ist Operator, verwaltet wird nur über `friends.sh`. Die Verbindung ist verschlüsselt. Offen ist nur der eine Port.

`etappe1-bots access` prüft diese Tabelle mit der echten Konfiguration. Ein kleiner Ersatzdienst spielt dabei Mojang.

## Was nicht geschützt ist

- **Schummeln:** Der Server prüft Bewegungen nicht. Nur Leute einladen, denen man vertraut.
- **Überlastung:** Gegen gezielte Angriffe auf die Leitung hilft nur der Anbieter.
- **Sichtbarkeit:** Wer die Adresse kennt, sieht in der Serverliste, dass ein Server läuft.
- **`/probe gegner`** hat keine Obergrenze. Zu viele Gegner machen den Server langsam.

Gästeliste und Protokoll enthalten Namen und IP-Adressen. Sie liegen neben dem Server, sind nur für das eigene Konto lesbar und gehören nicht ins Repo.
