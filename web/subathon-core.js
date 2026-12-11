/*
 * Areadox Subathon – gemeinsamer Kern für Overlay und Dock
 * - Streamer.bot-WebSocket-Client (mit optionaler Passwort-Authentifizierung)
 * - "Bus": Nachrichten zwischen Overlay und Dock über die Streamer.bot-Action "Subathon Bus"
 * - Hilfsfunktionen für Zeitangaben
 */
(function (global) {
  "use strict";

  // ---------- SHA-256 (rein in JS, weil crypto.subtle über http:// im LAN nicht verfügbar ist) ----------
  function sha256(bytes) {
    const K = new Uint32Array([
      0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
      0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
      0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
      0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
      0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
      0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
      0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
      0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2]);
    const H = new Uint32Array([0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19]);
    const l = bytes.length;
    const n = ((l + 9 + 63) >> 6) << 6;
    const m = new Uint8Array(n);
    m.set(bytes); m[l] = 0x80;
    const dv = new DataView(m.buffer);
    dv.setUint32(n - 4, (l * 8) >>> 0); dv.setUint32(n - 8, Math.floor(l / 0x20000000));
    const w = new Uint32Array(64);
    const r = (x, s) => (x >>> s) | (x << (32 - s));
    for (let o = 0; o < n; o += 64) {
      for (let i = 0; i < 16; i++) w[i] = dv.getUint32(o + i * 4);
      for (let i = 16; i < 64; i++) {
        const s0 = r(w[i-15],7) ^ r(w[i-15],18) ^ (w[i-15] >>> 3);
        const s1 = r(w[i-2],17) ^ r(w[i-2],19) ^ (w[i-2] >>> 10);
        w[i] = (w[i-16] + s0 + w[i-7] + s1) >>> 0;
      }
      let [a,b,c,d,e,f,g,h] = H;
      for (let i = 0; i < 64; i++) {
        const t1 = (h + (r(e,6) ^ r(e,11) ^ r(e,25)) + ((e & f) ^ (~e & g)) + K[i] + w[i]) >>> 0;
        const t2 = ((r(a,2) ^ r(a,13) ^ r(a,22)) + ((a & b) ^ (a & c) ^ (b & c))) >>> 0;
        h = g; g = f; f = e; e = (d + t1) >>> 0; d = c; c = b; b = a; a = (t1 + t2) >>> 0;
      }
      H[0]+=a; H[1]+=b; H[2]+=c; H[3]+=d; H[4]+=e; H[5]+=f; H[6]+=g; H[7]+=h;
    }
    const out = new Uint8Array(32);
    const odv = new DataView(out.buffer);
    for (let i = 0; i < 8; i++) odv.setUint32(i * 4, H[i]);
    return out;
  }
  const utf8 = (s) => new TextEncoder().encode(s);
  const b64 = (bytes) => btoa(String.fromCharCode.apply(null, bytes));
  const sha256b64 = (s) => b64(sha256(utf8(s)));

  // ---------- Streamer.bot-Client ----------
  class SBClient {
    constructor(opts) {
      this.host = opts.host || "127.0.0.1";
      this.port = opts.port || 8080;
      this.endpoint = opts.endpoint || "/";
      this.password = opts.password || "";
      this.subscriptions = opts.subscriptions || {};
      this.onEvent = opts.onEvent || (() => {});
      this.onStatus = opts.onStatus || (() => {});
      this.onReady = opts.onReady || (() => {});
      this.ws = null;
      this.ready = false;
      this.retry = 0;
      this.seq = 0;
    }
    connect() {
      const url = `ws://${this.host}:${this.port}${this.endpoint}`;
      this.onStatus("connecting", url);
      let ws;
      try { ws = new WebSocket(url); } catch (e) { return this._scheduleReconnect(); }
      this.ws = ws;
      this.ready = false;
      let helloTimer = null;
      ws.onopen = () => {
        this.retry = 0;
        // Ältere Streamer.bot-Versionen senden kein "Hello" → nach kurzer Zeit trotzdem abonnieren
        helloTimer = setTimeout(() => { if (!this.ready) this._subscribe(); }, 1500);
      };
      ws.onmessage = (ev) => {
        let msg;
        try { msg = JSON.parse(ev.data); } catch { return; }
        if (msg.request === "Hello") {
          clearTimeout(helloTimer);
          const auth = msg.authentication;
          if (auth && auth.challenge && auth.salt) {
            if (!this.password) { this.onStatus("auth-missing"); return; }
            const secret = sha256b64(this.password + auth.salt);
            const authentication = sha256b64(secret + auth.challenge);
            this._send({ request: "Authenticate", id: "auth", authentication });
          } else {
            this._subscribe();
          }
          return;
        }
        if (msg.id === "auth") {
          if (msg.status === "ok") this._subscribe();
          else this.onStatus("auth-failed", msg.error || "");
          return;
        }
        if (msg.event) { this.onEvent(msg); return; }
        // Rohe Broadcasts (z. B. CPH.WebsocketBroadcastJson) kommen ohne "event"-Hülle an
        if (!msg.id) this.onEvent({ event: { source: "Raw", type: "Broadcast" }, data: msg });
      };
      ws.onclose = () => {
        clearTimeout(helloTimer);
        this.ready = false;
        this.onStatus("disconnected", url);
        this._scheduleReconnect();
      };
      ws.onerror = () => { /* onclose folgt */ };
    }
    _scheduleReconnect() {
      const delay = Math.min(10000, 1000 * Math.pow(1.6, this.retry++));
      setTimeout(() => this.connect(), delay);
    }
    _subscribe() {
      if (this.ready) return;
      // Jede Quelle einzeln abonnieren, damit eine unbekannte Kategorie nicht alles blockiert
      for (const [source, types] of Object.entries(this.subscriptions)) {
        this._send({ request: "Subscribe", id: "sub-" + source, events: { [source]: types } });
      }
      this.ready = true;
      this.onStatus("connected");
      this.onReady();
    }
    _send(obj) {
      if (this.ws && this.ws.readyState === 1) { this.ws.send(JSON.stringify(obj)); return true; }
      return false;
    }
    doAction(name, args) {
      return this._send({ request: "DoAction", id: "act-" + (++this.seq), action: { name }, args: args || {} });
    }
  }

  // ---------- Bus zwischen Overlay und Dock ----------
  const BUS_ACTION = "Subathon Bus";
  const seenBus = new Set();
  const busSenderId = Math.random().toString(36).slice(2, 10);
  function busSend(client, payload) {
    const msg = Object.assign({ subathon: 1, _id: busSenderId + "-" + Date.now() + "-" + Math.random().toString(36).slice(2, 6), _from: busSenderId }, payload);
    return client.doAction(BUS_ACTION, { payload: JSON.stringify(msg) });
  }
  // Sucht in einer Streamer.bot-Nachricht nach einem Bus-Paket (egal über welchen Weg es kam)
  function busExtract(msg) {
    const candidates = [];
    const d = msg && msg.data;
    candidates.push(d);
    if (d && typeof d === "object") {
      candidates.push(d.data, d.payload);
      const args = d.arguments || d.args;
      if (args) candidates.push(args.payload);
    }
    for (let c of candidates) {
      if (typeof c === "string") { try { c = JSON.parse(c); } catch { continue; } }
      if (c && typeof c === "object" && c.subathon === 1 && c._id) {
        if (seenBus.has(c._id)) return null;
        seenBus.add(c._id);
        if (seenBus.size > 500) seenBus.delete(seenBus.values().next().value);
        if (c._from === busSenderId) return null; // eigene Nachricht
        return c;
      }
    }
    return null;
  }

  // ---------- Windows-Programm "Subathon-Tool" ----------
  // Werden die Seiten vom Programm ausgeliefert (http://127.0.0.1:8095/…), läuft der Austausch
  // zwischen Overlay und Dock direkt über das Programm – ohne Streamer.bot-Action.
  async function api(path, body) {
    const opts = body === undefined ? { cache: "no-store" }
      : { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body), keepalive: true };
    const r = await fetch(path, opts);
    if (!r.ok) throw new Error(path + ": HTTP " + r.status);
    return r.json();
  }
  const App = {
    info: null,
    async detect() {
      if (!/^https?:$/.test(location.protocol)) return null;
      try {
        const j = await api("/api/info");
        this.info = j && j.app === "subathon-tool" ? j : null;
      } catch { this.info = null; }
      return this.info;
    },
    config() { return api("/api/config"); },
    saveConfig(c) { return api("/api/config", c); },
    state() { return api("/api/state"); },
    saveState(obj) { return api("/api/state", obj).catch(() => {}); },
  };

  // Bus: über das Programm (Server-Sent Events) oder über die Streamer.bot-Action "Subathon Bus"
  class Bus {
    constructor() { this.app = false; this.sb = null; this.handlers = []; this.open = false; this.onOpen = null; }
    useApp() {
      this.app = true;
      const es = new EventSource("/api/bus"); // verbindet sich bei Abbruch selbst neu
      es.onopen = () => { this.open = true; if (this.onOpen) this.onOpen(); };
      es.onerror = () => { this.open = false; };
      es.onmessage = (e) => this.feed({ data: e.data });
    }
    ready() { return this.app ? this.open : !!(this.sb && this.sb.ready); }
    send(payload) {
      if (this.app) {
        const msg = Object.assign({ subathon: 1, _id: busSenderId + "-" + Date.now() + "-" + Math.random().toString(36).slice(2, 6), _from: busSenderId }, payload);
        fetch("/api/bus", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(msg) }).catch(() => {});
        return true;
      }
      return this.sb && this.sb.ready ? busSend(this.sb, payload) : false;
    }
    // true, wenn die Nachricht ein Bus-Paket war
    feed(msg) {
      const p = busExtract(msg);
      if (p) this.handlers.forEach((h) => h(p));
      return !!p;
    }
    on(h) { this.handlers.push(h); }
  }

  // ---------- Zeit-Hilfen ----------
  // Akzeptiert: "10m", "1h30m", "90s", "2h", "1:30:00", "45:00", "5" (= Minuten), "1,5h"
  function parseDuration(input) {
    if (input == null) return null;
    const s = String(input).trim().toLowerCase().replace(",", ".");
    if (!s) return null;
    if (/^\d+(\.\d+)?$/.test(s)) return Math.round(parseFloat(s) * 60000);
    if (/^\d+(:\d{1,2}){1,2}$/.test(s)) {
      const p = s.split(":").map(Number);
      const [h, m, sec] = p.length === 3 ? p : [0, p[0], p[1]];
      return ((h * 60 + m) * 60 + sec) * 1000;
    }
    const re = /(\d+(?:\.\d+)?)\s*(d|h|std|m|min|s|sek|sec)/g;
    let total = 0, matched = "", mm;
    while ((mm = re.exec(s))) {
      const v = parseFloat(mm[1]);
      const unit = { d: 86400, h: 3600, std: 3600, m: 60, min: 60, s: 1, sek: 1, sec: 1 }[mm[2]];
      total += v * unit * 1000;
      matched += mm[0];
    }
    if (!matched || matched.replace(/\s/g, "") !== s.replace(/\s/g, "")) return null;
    return Math.round(total);
  }
  function formatDuration(ms, opts) {
    const neg = ms < 0;
    let t = Math.floor(Math.abs(ms) / 1000);
    const h = Math.floor(t / 3600); t -= h * 3600;
    const m = Math.floor(t / 60); const s = t - m * 60;
    const pad = (x) => String(x).padStart(2, "0");
    const str = (opts && opts.short && h === 0) ? `${m}:${pad(s)}` : `${pad(h)}:${pad(m)}:${pad(s)}`;
    return (neg ? "-" : "") + str;
  }
  function formatAdd(ms) {
    const sign = ms < 0 ? "−" : "+";
    let t = Math.round(Math.abs(ms) / 1000);
    const h = Math.floor(t / 3600); t -= h * 3600;
    const m = Math.floor(t / 60); const s = t - m * 60;
    if (h) return `${sign}${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
    return `${sign}${m}:${String(s).padStart(2, "0")}`;
  }

  function urlParams() {
    const p = new URLSearchParams(location.search);
    return {
      host: p.get("host") || "127.0.0.1",
      port: parseInt(p.get("port") || "8080", 10),
      endpoint: p.get("endpoint") || "/",
      password: p.get("password") || "",
      fromUrl: p.has("host") || p.has("port") || p.has("password") || p.has("endpoint"),
      raw: p,
    };
  }

  // Streamer.bot-Verbindung: URL-Parameter haben Vorrang, sonst die Einstellungen des Programms
  async function sbSettings(params) {
    if (params.fromUrl || !App.info) return params;
    try {
      const c = await App.config();
      return Object.assign({}, params, {
        host: c.sbHost || params.host,
        port: parseInt(c.sbPort, 10) || params.port,
        endpoint: c.sbEndpoint || params.endpoint,
        password: c.sbPassword || "",
      });
    } catch { return params; }
  }

  global.Subathon = { SBClient, Bus, App, busSend, busExtract, parseDuration, formatDuration, formatAdd, urlParams, sbSettings, sha256b64, BUS_ACTION };
})(window);
