# gatewatch

Terminal-Cockpit für den Threadgate-Server. Nur lesend, über `ssh schleuse`, ohne Passwort und ohne Änderung am Server.

## Wege, die es gab
Nur SSH (gewählt) · Panel-API (braucht das Admin-Passwort) · neuer Endpunkt im Go-Server (neues Ausrollen).

## Regeln
- Das Skript auf dem Server liest nur. Es ruft nie `wg showconf`, `wg show … dump`, `private-key` oder `preshared-keys` auf.
- Eine Abhängigkeit: `ratatui`. Threads statt async, `ssh`/`curl` als Unterprozesse.
- Oberfläche Deutsch, Code Englisch.

## Aufbau
| Datei | Aufgabe |
|---|---|
| `src/sample.rs` | Ausgabe des Server-Skripts parsen, Raten berechnen |
| `src/config.rs` | `~/.config/gatewatch/config`: Host, Gerätenamen, Web-Check |
| `src/source.rs` | SSH-Verbindung, VPN- und Web-Check, Demo-Werte |
| `src/ui.rs` | Zeichnen |
| `src/main.rs` | Start, Tasten, Schleife |

## Darauf achten
- Verbindung bricht ab: Fehler zeigen, alte Werte als veraltet markieren, neu verbinden.
- Zähler springen zurück (Neustart von wg0): Rate 0 statt Riesenwert.
- Unvollständiger oder kaputter Block: verwerfen.
- Gerät ohne Namen oder ohne Handshake: VPN-IP und „nie“ anzeigen.
- Kleines Terminal: nichts stürzt ab.
