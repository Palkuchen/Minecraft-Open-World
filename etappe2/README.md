# Etappe 2: Figuren sicher speichern und sterben lassen

- [Datenmodell und Übergabe](DATENMODELL.md)

| Ordner | Inhalt |
|---|---|
| `figures` | Modell, Regeln und Nachrichten. Keine Abhängigkeit von Server oder Datenbank. |
| `keeper` | Dienst mit Datenbank: Figuren, Tode, Chat und Gruppen |

    cargo test -p figures -p keeper
