# Subathon-Tool – subathon timer for OBS and Streamer.bot

[Deutsch](README.md) · **English**

A subathon countdown as an OBS browser source. Subs, gift subs, bits and optionally follows or raids extend the timer automatically. You control it from an OBS dock or with chat commands.

## Installation (Windows program)

1. Download **`Subathon-Tool-Setup.exe`** from [Releases](https://github.com/areadox/Subathon-Tool/releases) and run it. No admin rights needed.
2. Subathon-Tool starts and shows up as a stopwatch icon in the notification area of the taskbar. On first start the **setup page** opens in your browser with the following steps and links to copy.

The program serves the overlay and the control dock at `http://127.0.0.1:8095`. Overlay and dock talk to each other directly through the program. It also saves the timer state to a file.

### 1. Streamer.bot

*Servers/Clients → WebSocket Server*: tick “Auto Start” and click **Start Server** (default `127.0.0.1:8080`, endpoint `/`). Twitch must be connected in Streamer.bot with the broadcaster account. **Nothing else is needed in Streamer.bot**, in particular no action.

Different address, port or a WebSocket password: enter it in the dock under **Streamer.bot connection**. Overlay and dock then reconnect automatically.

### 2. Overlay in OBS

1. New source → *Browser*, URL `http://127.0.0.1:8095/subathon.html`
2. Width 800, height 400. The timer sits in the middle of the source, popups appear below it.
   To put it in the middle of the screen: right-click the source → *Transform* → *Center to Screen*.
3. **Turn OFF “Shutdown source when not visible”.** Otherwise events get lost while the scene is not active.
4. Use the overlay only **once**. If you need it in several scenes: as a nested scene or via “Paste (Reference)”, not as a second browser source.

The small red dot at the bottom right of the panel means: no connection to Streamer.bot. Once everything is connected, it disappears.

### 3. Dock in OBS

*Docks → Custom Browser Docks…*, name `Subathon`, URL `http://127.0.0.1:8095/subathon-dock.html`.

The top of the dock must say “Connected to overlay and Streamer.bot”.

| Dock shows | Cause |
|---|---|
| Subathon-Tool not reachable | The program is not running (Start menu → Subathon-Tool) |
| Waiting for overlay … | The browser source in OBS is not active |
| Overlay running, but Streamer.bot … | WebSocket server in Streamer.bot is off, or password/port are wrong |

### Notification area menu

Right-click the stopwatch icon: open control in browser, setup & links, copy overlay/dock link, *Start with Windows*, *Check for updates*, open data folder, quit. Double-click opens the setup page.

The program reports new versions at startup (can be turned off in the menu) and installs them on request; the timer keeps running.

## Alternative: without the program (your own web server)

The files in `web/` also work on any web server. Then overlay and dock talk to each other through Streamer.bot, which needs an action:

1. In Streamer.bot under *Actions*, create an action named **`Subathon Bus`** (no trigger).
2. Add the sub-action *Core → C# → Execute C# Code* with the contents of `streamerbot/SubathonBus.cs`, then **Compile** and **Save and Compile**.
3. Set up overlay and dock as above, just with your web server's address. If the WebSocket server uses a password, add `?password=YOURPASSWORD` to both URLs; if Streamer.bot runs on a different computer than OBS, also add `&host=IP` (and `&port=…` if not 8080).

## Usage

**Dock:** start/pause, *Show placeholder* (shows “No subathon right now” instead of the time) and *Hide completely* (the overlay shows nothing) – in both cases the timer keeps running in the background, quick ±1m/5m/10m/1h buttons, free time input (`15m`, `1h30m`, `2:00:00`, `45` = minutes) to add, remove or set, happy hour (x1.5 / x2 / x3, optionally time-limited), statistics, history, settings.

**Chat (mods and broadcaster only):**

| Command | Effect |
|---|---|
| `!sa start` / `!sa resume` | Start / resume the timer |
| `!sa pause` | Pause |
| `!sa add 10m` | Add 10 minutes |
| `!sa minus 5m` | Remove 5 minutes |
| `!sa set 2h` | Set remaining time to 2 hours |
| `!sa happy 2 30m` | Happy hour x2 for 30 minutes |
| `!sa happy off` | Stop happy hour |
| `!sa hide` / `!sa show` | Show placeholder “No subathon right now” / show timer again |
| `!sa invisible` / `!sa visible` | Hide overlay completely / show again |

`!subathon` works instead of `!sa`. Chat commands also work without the dock. The German commands (`weiter`, `ausblenden`, `einblenden`, `unsichtbar`, `sichtbar`, `happy aus`) work too, regardless of the language setting.

## Language

Overlay, dock, setup page and the notification area menu are available in **German and English**. Change it in the dock under *Settings → Sprache / Language*:

- **Automatic** (default): German if Windows or OBS runs in German, otherwise English
- **Deutsch** or **English**: fixed

The dock history is translated when you switch. If the placeholder text is empty, the default text of the language is shown (“No subathon right now” or “Gerade kein Subathon”).

## Default values

All values can be changed in the dock under *Settings*. Times are entered in minutes (decimals work, e.g. 2.5), the maximum duration in hours. You also set the placeholder there; leave it empty for the default text. If it consists only of digits, `?`, `:` and `-`, it uses the same grid as the time; otherwise it appears as normal text. Settings are saved together with the timer state.

| Event | Time |
|---|---|
| Start time | 4 h |
| Prime / Tier 1 | 5 min |
| Tier 2 | 10 min |
| Tier 3 | 25 min |
| Gift sub | like a sub of that tier × gift factor (1) |
| Bits | 1 min per 100 bits (from 100 bits) |
| Follow | off (each user counts only once, against follow spam) |
| Raid | off (time per viewer, from 5 viewers) |
| Max. total duration | off |

Happy hour only affects events, not manual changes. With the placeholder, the overlay shows only that text: no badge and no “+5:00” popups. Hidden completely, the browser source is empty. Events keep counting in both cases.

## Look via URL

Simply add parameters to the overlay URL, e.g. `subathon.html?scale=1.5&accent=9b5cff&title=AREADOX%20SUBATHON`

| Parameter | Meaning |
|---|---|
| `scale` | Size, e.g. `0.8` or `1.5` |
| `accent` | Main color as hex without `#` (default `00e5ff`) |
| `accent2` | Color of the happy hour badge (default `ff3d81`) |
| `title` | Heading (leave empty with `title=`) |
| `pos` | Position in the source: `center` (default), `top` (top center), `bottom` (bottom center), `left` (top left) |
| `panel=0` | No background panel, text only |
| `popups=0` | No “+5:00 · name” popups |
| `lang` | Fix the language for this source only: `de` or `en` (otherwise the dock setting applies) |
| `id=xyz` | Separate storage, in case you ever need two independent timers |

## Good to know

- The timer state is saved in the OBS browser source's storage and, with the program, also in `%APPDATA%\Subathon-Tool\state.json`. It survives OBS restarts, PC restarts and “Refresh cache of current page”; a running timer keeps counting in the meantime.
- The data folder `%APPDATA%\Subathon-Tool` also contains `config.json` (e.g. `"port"` if 8095 is already taken, `"language"`) and the log `subathon-tool.log`.
- A gifted 10-bomb counts exactly once (via the GiftBomb event; the individual GiftSub events of the bomb are ignored).
- Test events from Streamer.bot (right-click a trigger → *Test*) count as well. Handy for trying it out; afterwards click **Reset timer** in the dock.

## Development

- `web/` – overlay, dock, setup page (embedded into the .exe); texts are in the `I18N` dictionary in `web/subathon-core.js`
- `src/` – Rust program: local server (`server.rs`), notification area icon (`tray.rs`), updates (`update.rs`), language (`lang.rs`)
- `installer/` – Inno Setup script (German and English)
- `streamerbot/` – C# action for use without the program

Every push builds the .exe and the installer via GitHub Actions (as an artifact). A release is created via *Actions → EXE bauen → Run workflow* with a version number (e.g. `0.0.3`) or with a tag `v0.0.3`.

Without Windows, the server can be started for testing like this: `cargo run -- --headless --port 8095`.

## Support

If the program helps you, I'd appreciate a coffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – voluntary, no strings attached.

## License

Copyright (C) 2026 areadox

Subathon-Tool is free software: you can redistribute and modify it under the terms of the **GNU General Public License, version 3** or (at your option) any later version – commercially as well. Anyone distributing a modified version must also publish its source code under the GPL. Subathon-Tool comes without any warranty. See [LICENSE](LICENSE) for the full text.
