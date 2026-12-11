# Subathon-Tool – Subathon-Timer für OBS und Streamer.bot

Ein Subathon-Countdown als OBS-Browserquelle. Subs, Gift Subs, Bits und optional Follows oder Raids verlängern den Timer automatisch. Gesteuert wird er über ein OBS-Dock oder per Chat-Befehl.

## Dateien

| Datei | Zweck |
|---|---|
| `subathon.html` | Das Overlay mit dem Timer (Browserquelle in OBS) |
| `subathon-dock.html` | Das Steuerpult (benutzerdefiniertes Browser-Dock in OBS) |
| `subathon-core.js` | Gemeinsamer Code; muss im selben Ordner liegen |
| `SubathonBus.cs` | C#-Code für die Streamer.bot-Action „Subathon Bus“ |

## Einrichtung

### 1. Dateien auf den Overlay-Server legen

Kopiere `subathon.html`, `subathon-dock.html` und `subathon-core.js` per Samba in den Overlay-Ordner. Danach erreichst du sie unter:

- `http://192.168.0.49:8090/areadox/subathon.html`
- `http://192.168.0.49:8090/areadox/subathon-dock.html`

### 2. Streamer.bot vorbereiten

1. **WebSocket-Server einschalten:** *Servers/Clients → WebSocket Server*. Standard ist `127.0.0.1:8080`, Endpoint `/`. Aktiviere „Auto Start“ und klicke auf „Start Server“.
2. **Action anlegen:** Lege unter *Actions* eine neue Action mit genau diesem Namen an: **`Subathon Bus`**. Trigger braucht sie keinen.
3. Gib ihr eine Sub-Action *Core → C# → Execute C# Code*. Füge den Inhalt von `SubathonBus.cs` ein, klicke auf **Compile** und dann auf **Save and Compile**.

Twitch muss in Streamer.bot mit Broadcaster-Account verbunden sein, wie für deine anderen Actions auch.

> Läuft der WebSocket-Server mit Passwort (*Authentication* aktiviert), häng `?password=DEINPASSWORT` an beide URLs. Läuft Streamer.bot auf einem anderen Rechner als OBS, häng zusätzlich `&host=IP` an (und `&port=…`, falls nicht 8080).

### 3. Overlay in OBS

1. Füge eine Quelle vom Typ *Browser* hinzu, URL: `http://192.168.0.49:8090/areadox/subathon.html`
2. Breite 800, Höhe 400. Der Timer sitzt mittig in der Quelle, die Popups erscheinen darunter.
   Um ihn in die Bildmitte zu setzen: Rechtsklick auf die Quelle → *Transformieren* → *Auf Bildschirm zentrieren*.
3. **„Quelle herunterfahren, wenn nicht sichtbar“ AUSschalten.** Sonst gehen Events verloren, solange die Szene nicht aktiv ist.
4. Benutze das Overlay nur **einmal**. Wenn du es in mehreren Szenen brauchst: als verschachtelte Szene oder per „Referenz einfügen“, nicht als zweite Browserquelle.

Der kleine rote Punkt unten rechts im Panel heißt: keine Verbindung zu Streamer.bot. Ist alles verbunden, verschwindet er.

### 4. Dock in OBS

*Docks → Benutzerdefinierte Browser-Docks…*, Name `Subathon`, URL `http://192.168.0.49:8090/areadox/subathon-dock.html`.

Oben im Dock muss „Verbunden mit Overlay“ stehen. Bei „warte auf Overlay …“ ist die Browserquelle nicht aktiv, oder die Action `Subathon Bus` fehlt bzw. heißt anders.

## Bedienung

**Dock:** Start/Pause, Timer ausblenden (das Overlay zeigt dann einen Platzhalter, der Timer läuft im Hintergrund weiter), schnelle ±1m/5m/10m/1h-Knöpfe, freie Zeiteingabe (`15m`, `1h30m`, `2:00:00`, `45` = Minuten) zum Addieren, Abziehen oder Setzen, Happy Hour (x1,5 / x2 / x3, optional zeitbegrenzt), Statistik, Verlauf, Einstellungen.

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

Statt `!sa` geht auch `!subathon`. Die Chat-Befehle funktionieren auch ohne die Bus-Action.

## Standardwerte

Alle Werte lassen sich im Dock unter *Einstellungen* ändern. Zeiten gibst du dort in Minuten ein (Kommazahlen gehen, z. B. 2,5), die Höchstdauer in Stunden. Dort stellst du auch den Platzhalter ein, Standard ist „Gerade kein Subathon“. Besteht er nur aus Ziffern, `?`, `:` und `-`, steht er im gleichen Raster wie die Zeit; sonst erscheint er als normaler Text. Gespeichert werden sie im Overlay.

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

Happy Hour wirkt nur auf Events, nicht auf manuelle Änderungen. Bei ausgeblendetem Timer zeigt das Overlay nur den Platzhalter: keine Plakette und keine „+5:00“-Einblendungen. Events zählen trotzdem weiter.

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
| `id=xyz` | Eigener Speicherplatz, falls du mal zwei getrennte Timer brauchst |

## Gut zu wissen

- Der Timerstand wird im Browserspeicher der OBS-Browserquelle gesichert. OBS-Neustart oder „Seite neu laden“ übersteht er; läuft der Timer, zählt er in der Zwischenzeit weiter.
- Ein verschenkter 10er-Bomb wird genau einmal gezählt (über das GiftBomb-Event; die einzelnen GiftSub-Events der Bombe werden ignoriert).
- Test-Events aus Streamer.bot (Rechtsklick auf einen Trigger → *Test*) zählen ebenfalls. Zum Ausprobieren also praktisch, danach im Dock **Timer zurücksetzen**.
