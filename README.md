# Subathon-Tool – Subathon-Timer für OBS und Streamer.bot

**Deutsch** · [English](README.en.md)

Ein Subathon-Countdown als OBS-Browserquelle. Subs, Gift Subs, Bits und optional Follows oder Raids verlängern den Timer automatisch. Gesteuert wird er über ein OBS-Dock oder per Chat-Befehl.

## Installation (Windows-Programm)

1. **`Subathon-Tool-Setup.exe`** unter [Releases](https://github.com/areadox/Subathon-Tool/releases) herunterladen und ausführen. Admin-Rechte braucht es nicht.
2. Das Subathon-Tool startet und erscheint als Stoppuhr-Symbol im Infobereich der Taskleiste. Beim ersten Start öffnet sich die **Einrichtungsseite** im Browser; dort stehen die folgenden Schritte mit Links zum Kopieren.

Das Programm stellt Overlay und Steuer-Dock unter `http://127.0.0.1:8095` bereit. Overlay und Dock tauschen sich direkt über das Programm aus. Den Timerstand sichert es zusätzlich als Datei.

### 1. Streamer.bot

*Servers/Clients → WebSocket Server*: „Auto Start“ anhaken und **Start Server** klicken (Standard `127.0.0.1:8080`, Endpoint `/`). Twitch muss in Streamer.bot mit dem Broadcaster-Account verbunden sein. **Mehr ist in Streamer.bot nicht nötig**, insbesondere keine Action.

Andere Adresse, anderer Port oder ein WebSocket-Passwort: im Dock unter **Streamer.bot-Verbindung** eintragen. Overlay und Dock verbinden sich danach automatisch neu.

### 2. Overlay in OBS

1. Neue Quelle → *Browser*, URL `http://127.0.0.1:8095/subathon.html`
2. Breite 800, Höhe 400. Der Timer sitzt mittig in der Quelle, die Popups erscheinen darunter.
   Um ihn in die Bildmitte zu setzen: Rechtsklick auf die Quelle → *Transformieren* → *Auf Bildschirm zentrieren*.
3. **„Quelle herunterfahren, wenn nicht sichtbar“ AUSschalten.** Sonst gehen Events verloren, solange die Szene nicht aktiv ist.
4. Benutze das Overlay nur **einmal**. Wenn du es in mehreren Szenen brauchst: als verschachtelte Szene oder per „Referenz einfügen“, nicht als zweite Browserquelle.

Der kleine rote Punkt unten rechts im Panel heißt: keine Verbindung zu Streamer.bot. Ist alles verbunden, verschwindet er.

### 3. Dock in OBS

*Docks → Benutzerdefinierte Browser-Docks…*, Name `Subathon`, URL `http://127.0.0.1:8095/subathon-dock.html`.

Oben im Dock muss „Verbunden mit Overlay und Streamer.bot“ stehen.

| Anzeige im Dock | Ursache |
|---|---|
| Subathon-Tool nicht erreichbar | Das Programm läuft nicht (Startmenü → Subathon-Tool) |
| Warte auf Overlay … | Die Browserquelle in OBS ist nicht aktiv |
| Overlay läuft, aber Streamer.bot … | WebSocket-Server in Streamer.bot aus, oder Passwort/Port stimmen nicht |

### Menü im Infobereich

Rechtsklick auf das Stoppuhr-Symbol: Steuerung im Browser öffnen, Einrichtung & Links, Overlay-/Dock-Link kopieren, *Mit Windows starten*, *Nach Updates suchen*, Datenordner öffnen, Beenden. Doppelklick öffnet die Einrichtungsseite.

Neue Versionen meldet das Programm beim Start selbst (abschaltbar im Menü) und installiert sie auf Wunsch; der Timer läuft dabei weiter.

## Alternative: ohne Programm (eigener Webserver)

Die Dateien aus `web/` funktionieren auch auf einem beliebigen Webserver, z. B. dem Overlay-Server (`http://192.168.0.49:8090/areadox/`). Dann läuft der Austausch zwischen Overlay und Dock über Streamer.bot, und dafür braucht es eine Action:

1. In Streamer.bot unter *Actions* eine Action namens **`Subathon Bus`** anlegen (ohne Trigger).
2. Sub-Action *Core → C# → Execute C# Code* mit dem Inhalt von `streamerbot/SubathonBus.cs`, dann **Compile** und **Save and Compile**.
3. Overlay und Dock wie oben einrichten, nur mit der Adresse des Webservers. Läuft der WebSocket-Server mit Passwort, `?password=DEINPASSWORT` an beide URLs hängen; läuft Streamer.bot auf einem anderen Rechner als OBS, zusätzlich `&host=IP` (und `&port=…`, falls nicht 8080).

## Bedienung

**Dock:** Start/Pause, *Platzhalter zeigen* (statt der Zeit steht „Gerade kein Subathon“) und *Ganz ausblenden* (das Overlay zeigt gar nichts) – in beiden Fällen läuft der Timer im Hintergrund weiter, schnelle ±1m/5m/10m/1h-Knöpfe, freie Zeiteingabe (`15m`, `1h30m`, `2:00:00`, `45` = Minuten) zum Addieren, Abziehen oder Setzen, Happy Hour (x1,5 / x2 / x3, optional zeitbegrenzt), Statistik, Verlauf, Einstellungen.

**Chat (nur Mods und Broadcaster):**

| Befehl | Wirkung |
|---|---|
| `!sa start` / `!sa weiter` | Timer starten / fortsetzen |
| `!sa pause` | Pausieren |
| `!sa add 10m` | 10 Minuten dazu |
| `!sa minus 5m` | 5 Minuten abziehen |
| `!sa set 2h` | Restzeit auf 2 Stunden setzen |
| `!sa happy 2 30m` | Happy Hour x2 für 30 Minuten |
| `!sa happy aus` | Happy Hour beenden |
| `!sa ausblenden` / `!sa einblenden` | Platzhalter „Gerade kein Subathon“ zeigen / Timer wieder zeigen |
| `!sa unsichtbar` / `!sa sichtbar` | Overlay ganz ausblenden / wieder zeigen |

Statt `!sa` geht auch `!subathon`. Die Chat-Befehle funktionieren auch ohne Dock. Die englischen Befehle (`resume`, `hide`, `show`, `invisible`, `visible`, `happy off`) gehen ebenfalls, unabhängig von der eingestellten Sprache.

## Sprache

Overlay, Dock, Einrichtungsseite und das Menü im Infobereich gibt es auf **Deutsch und Englisch**. Umstellen im Dock unter *Einstellungen → Sprache / Language*:

- **Automatisch** (Standard): Deutsch, wenn Windows bzw. OBS auf Deutsch läuft, sonst Englisch
- **Deutsch** oder **English**: fest eingestellt

Der Verlauf im Dock wird beim Umschalten mit übersetzt. Ist der Platzhalter-Text leer, erscheint der Standardtext der Sprache („Gerade kein Subathon“ bzw. „No subathon right now“).

## Standardwerte

Alle Werte lassen sich im Dock unter *Einstellungen* ändern. Zeiten gibst du dort in Minuten ein (Kommazahlen gehen, z. B. 2,5), die Höchstdauer in Stunden. Dort stellst du auch den Platzhalter ein; leer lassen ergibt „Gerade kein Subathon“ bzw. auf Englisch „No subathon right now“. Besteht er nur aus Ziffern, `?`, `:` und `-`, steht er im gleichen Raster wie die Zeit; sonst erscheint er als normaler Text. Gespeichert werden sie zusammen mit dem Timerstand.

| Event | Zeit |
|---|---|
| Startzeit | 4 h |
| Prime / Tier 1 | 5 min |
| Tier 2 | 10 min |
| Tier 3 | 25 min |
| Gift Sub | wie Sub des Tiers × Gift-Faktor (1) |
| Bits | 1 min pro 100 Bits (ab 100 Bits) |
| Follow | aus (jeder Nutzer zählt nur einmal, gegen Follow-Spam) |
| Raid | aus (Sekunden pro Zuschauer, ab 5 Zuschauern) |
| Max. Gesamtdauer | aus |

Happy Hour wirkt nur auf Events, nicht auf manuelle Änderungen. Mit Platzhalter zeigt das Overlay nur diesen Text: keine Plakette und keine „+5:00“-Einblendungen. Ganz ausgeblendet ist die Browserquelle leer. Events zählen in beiden Fällen weiter.

## Optik per URL

Parameter einfach an die Overlay-URL hängen, z. B. `subathon.html?scale=1.5&accent=9b5cff&title=AREADOX%20SUBATHON`

| Parameter | Bedeutung |
|---|---|
| `scale` | Größe, z. B. `0.8` oder `1.5` |
| `accent` | Hauptfarbe als Hex ohne `#` (Standard `00e5ff`) |
| `accent2` | Farbe der Happy-Hour-Plakette (Standard `ff3d81`) |
| `title` | Überschrift (leer lassen mit `title=`) |
| `pos` | Lage in der Quelle: `center` (Standard), `top` (oben mittig), `bottom` (unten mittig), `left` (oben links) |
| `panel=0` | Ohne Hintergrund-Panel, nur Schrift |
| `popups=0` | Keine „+5:00 · Name“-Einblendungen |
| `lang` | Sprache nur für diese Quelle festlegen: `de` oder `en` (sonst gilt die Einstellung im Dock) |
| `id=xyz` | Eigener Speicherplatz, falls du mal zwei getrennte Timer brauchst |

## Gut zu wissen

- Der Timerstand wird im Browserspeicher der OBS-Browserquelle gesichert und mit dem Programm zusätzlich in `%APPDATA%\Subathon-Tool\state.json`. OBS-Neustart, PC-Neustart oder „Seite neu laden“ übersteht er; läuft der Timer, zählt er in der Zwischenzeit weiter.
- Im Datenordner `%APPDATA%\Subathon-Tool` liegen außerdem `config.json` (z. B. `"port"`, falls 8095 schon belegt ist) und das Protokoll `subathon-tool.log`.
- Ein verschenkter 10er-Bomb wird genau einmal gezählt (über das GiftBomb-Event; die einzelnen GiftSub-Events der Bombe werden ignoriert).
- Test-Events aus Streamer.bot (Rechtsklick auf einen Trigger → *Test*) zählen ebenfalls. Zum Ausprobieren also praktisch, danach im Dock **Timer zurücksetzen**.

## Entwicklung

- `web/` – Overlay, Dock, Einrichtungsseite (werden in die .exe eingebettet)
- `src/` – Rust-Programm: lokaler Server (`server.rs`), Taskleisten-Symbol (`tray.rs`), Updates (`update.rs`), Sprache (`lang.rs`)
- Texte der Web-Seiten stehen im Wörterbuch `I18N` in `web/subathon-core.js` (Deutsch und Englisch)
- `installer/` – Inno-Setup-Skript
- `streamerbot/` – C#-Action für den Betrieb ohne Programm

Jeder Push baut über GitHub Actions die .exe und den Installer (als Artefakt). Ein Release entsteht über *Actions → EXE bauen → Run workflow* mit einer Versionsnummer (z. B. `0.0.1`) oder über ein Tag `v0.0.1`.

Ohne Windows lässt sich der Server zum Testen auch so starten: `cargo run -- --headless --port 8095`.

## Unterstützen

Wenn dir das Programm hilft, freue ich mich über einen Kaffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – freiwillig und ohne Gegenleistung.

## Lizenz

Copyright (C) 2026 areadox

Subathon-Tool ist freie Software: Sie dürfen es unter den Bedingungen der **GNU General Public License, Version 3** oder (nach Ihrer Wahl) jeder späteren Version weitergeben und verändern – auch gewerblich. Wer eine veränderte Version weitergibt, muss deren Quellcode ebenfalls unter der GPL offenlegen. Subathon-Tool wird ohne jede Gewährleistung bereitgestellt. Den vollständigen Text finden Sie in [LICENSE](LICENSE).
