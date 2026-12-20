//! Symbol im Infobereich der Taskleiste mit Menü; startet den lokalen Server.

use crate::config::{self, Config, APP_NAME, APP_VERSION};
use crate::lang::tr;
use crate::server::Server;
use crate::update;
use crate::win::{self, copy_into, wide};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_ERROR, NIIF_INFO, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetSystemMetrics, LoadIconW, LoadImageW, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow,
    SetMenuDefaultItem, TrackPopupMenu, TranslateMessage, HICON, HMENU, IDI_APPLICATION,
    IMAGE_ICON, LR_DEFAULTCOLOR, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG,
    SM_CXSMICON, SM_CYSMICON, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CONTEXTMENU,
    WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};

const WM_TRAY: u32 = WM_APP + 1;
const WM_NOTICE: u32 = WM_APP + 2;
const WM_APP_QUIT: u32 = WM_APP + 3;

const CLASS: &str = "SubathonToolTrayWindow";
/// Gleicher Name wie im Installer (CheckForMutexes)
const MUTEX: &str = "SubathonToolTray";

const ID_DOCK: usize = 10;
const ID_HELP: usize = 11;
const ID_COPY_OVERLAY: usize = 12;
const ID_COPY_DOCK: usize = 13;
const ID_AUTOSTART: usize = 20;
const ID_UPDATE: usize = 21;
const ID_AUTOUPDATE: usize = 22;
const ID_FOLDER: usize = 23;
const ID_QUIT: usize = 99;

struct State {
    cfg: Arc<Mutex<Config>>,
    base_url: String,
    icon: usize,
    taskbar_created: u32,
}

static STATE: OnceLock<State> = OnceLock::new();
static HWND_VAL: AtomicUsize = AtomicUsize::new(0);
static UPDATE_RUNNING: AtomicBool = AtomicBool::new(false);

fn state() -> &'static State {
    STATE.get().expect("Tray-Zustand nicht gesetzt")
}

fn cfg() -> Config {
    state().cfg.lock().unwrap().clone()
}

fn update_cfg(f: impl FnOnce(&mut Config)) {
    let mut c = state().cfg.lock().unwrap();
    f(&mut c);
    if let Err(e) = config::save(&c) {
        crate::log(&format!("config.json konnte nicht gespeichert werden: {e}"));
    }
}

struct Notice {
    title: String,
    text: String,
    error: bool,
}

/// Sprechblase am Tray-Symbol (aus jedem Thread aufrufbar)
pub fn notice(title: &str, text: &str, error: bool) {
    let hwnd = HWND_VAL.load(Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }
    let ptr = Box::into_raw(Box::new(Notice {
        title: title.into(),
        text: text.into(),
        error,
    }));
    if unsafe { PostMessageW(hwnd as HWND, WM_NOTICE, 0, ptr as LPARAM) } == 0 {
        drop(unsafe { Box::from_raw(ptr) });
    }
}

pub fn quit() {
    let hwnd = HWND_VAL.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd as HWND, WM_APP_QUIT, 0, 0) };
    }
}

fn single_instance(wait: Duration) -> bool {
    let name = wide(MUTEX);
    let deadline = Instant::now() + wait;
    loop {
        let h = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        let err = unsafe { GetLastError() };
        if !h.is_null() && err != ERROR_ALREADY_EXISTS {
            return true; // Handle bleibt bis Programmende offen
        }
        if !h.is_null() {
            unsafe { CloseHandle(h) };
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(500));
    }
}

fn nid(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = hwnd;
    n.uID = 1;
    n
}

fn add_icon(hwnd: HWND) {
    let mut n = nid(hwnd);
    n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    n.uCallbackMessage = WM_TRAY;
    n.hIcon = state().icon as HICON;
    copy_into(&mut n.szTip, &format!("{APP_NAME} {APP_VERSION}"));
    unsafe { Shell_NotifyIconW(NIM_ADD, &n) };
}

fn remove_icon(hwnd: HWND) {
    let n = nid(hwnd);
    unsafe { Shell_NotifyIconW(NIM_DELETE, &n) };
}

fn balloon(hwnd: HWND, notice: &Notice) {
    let mut n = nid(hwnd);
    n.uFlags = NIF_INFO;
    copy_into(&mut n.szInfoTitle, &notice.title);
    copy_into(&mut n.szInfo, &notice.text);
    n.dwInfoFlags = if notice.error { NIIF_ERROR } else { NIIF_INFO };
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &n) };
}

fn load_icon() -> HICON {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let icon = LoadImageW(
            hinst,
            1usize as *const u16, // Ressourcen-ID 1 (build.rs)
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        }
    }
}

unsafe fn item(menu: HMENU, flags: u32, id: usize, text: &str) {
    let w = wide(text);
    AppendMenuW(menu, flags, id, w.as_ptr());
}

unsafe fn check(menu: HMENU, id: usize, text: &str, on: bool) {
    item(
        menu,
        MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED },
        id,
        text,
    );
}

unsafe fn separator(menu: HMENU) {
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
}

fn show_menu(hwnd: HWND) {
    let c = cfg();
    let cmd = unsafe {
        let menu = CreatePopupMenu();
        item(
            menu,
            MF_STRING | MF_GRAYED,
            1,
            &format!("{APP_NAME} {APP_VERSION}"),
        );
        separator(menu);
        item(
            menu,
            MF_STRING,
            ID_DOCK,
            tr("Steuerung im Browser öffnen", "Open control in browser"),
        );
        item(
            menu,
            MF_STRING,
            ID_HELP,
            tr("Einrichtung && Links …", "Setup && links …"),
        );
        item(
            menu,
            MF_STRING,
            ID_COPY_OVERLAY,
            tr("Overlay-Link kopieren", "Copy overlay link"),
        );
        item(
            menu,
            MF_STRING,
            ID_COPY_DOCK,
            tr("Dock-Link kopieren", "Copy dock link"),
        );
        SetMenuDefaultItem(menu, ID_HELP as u32, 0);
        separator(menu);
        check(
            menu,
            ID_AUTOSTART,
            tr("Mit Windows starten", "Start with Windows"),
            win::autostart_enabled(),
        );
        item(
            menu,
            MF_STRING,
            ID_UPDATE,
            tr("Nach Updates suchen …", "Check for updates …"),
        );
        check(
            menu,
            ID_AUTOUPDATE,
            tr(
                "Automatisch nach Updates suchen",
                "Check for updates automatically",
            ),
            c.auto_update_check,
        );
        item(
            menu,
            MF_STRING,
            ID_FOLDER,
            tr("Datenordner öffnen", "Open data folder"),
        );
        separator(menu);
        item(menu, MF_STRING, ID_QUIT, tr("Beenden", "Quit"));

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        cmd
    };
    if cmd > 0 {
        handle_command(cmd as usize);
    }
}

fn copy_link(path: &str, title: &str) {
    let url = format!("{}{path}", state().base_url);
    if win::set_clipboard(&url) {
        notice(title, &url, false);
    } else {
        notice(tr("Kopieren fehlgeschlagen", "Copying failed"), &url, true);
    }
}

fn handle_command(id: usize) {
    let base = state().base_url.clone();
    match id {
        ID_DOCK => win::open(&format!("{base}/subathon-dock.html")),
        ID_HELP => win::open(&format!("{base}/")),
        ID_COPY_OVERLAY => copy_link(
            "/subathon.html",
            tr("Overlay-Link kopiert", "Overlay link copied"),
        ),
        ID_COPY_DOCK => copy_link(
            "/subathon-dock.html",
            tr("Dock-Link kopiert", "Dock link copied"),
        ),
        ID_AUTOSTART => {
            let on = !win::autostart_enabled();
            if let Err(e) = win::set_autostart(on) {
                win::message(
                    &format!(
                        "{}\n{e}",
                        tr(
                            "Autostart konnte nicht geändert werden:",
                            "Could not change autostart:"
                        )
                    ),
                    true,
                );
            }
        }
        ID_UPDATE => update_check(false),
        ID_AUTOUPDATE => update_cfg(|c| c.auto_update_check = !c.auto_update_check),
        ID_FOLDER => {
            let _ = std::fs::create_dir_all(config::data_dir());
            win::open(&config::data_dir().display().to_string());
        }
        ID_QUIT => quit(),
        _ => {}
    }
}

/// Sucht im Hintergrund nach einer neuen Version. `silent`: nur melden, wenn es eine gibt.
fn update_check(silent: bool) {
    if UPDATE_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                UPDATE_RUNNING.store(false, Ordering::SeqCst);
            }
        }
        let _reset = Reset;
        match update::check() {
            Ok(Some(info)) => {
                if silent && cfg().skipped_version == info.version {
                    return;
                }
                let mut text = if crate::lang::english() {
                    format!(
                        "Version {} is available (installed: {APP_VERSION}).",
                        info.version
                    )
                } else {
                    format!(
                        "Version {} ist verfügbar (installiert: {APP_VERSION}).",
                        info.version
                    )
                };
                if !info.notes.is_empty() {
                    let notes: String = info.notes.chars().take(600).collect();
                    text.push_str(&format!("\n\n{notes}"));
                }
                text.push_str(tr(
                    "\n\nJetzt installieren? Das Subathon-Tool startet danach neu; der Timer läuft weiter.",
                    "\n\nInstall now? Subathon-Tool restarts afterwards; the timer keeps running.",
                ));
                if win::ask(&text) {
                    match update::download_and_run(&info) {
                        Ok(()) => quit(),
                        Err(e) => win::message(
                            &format!("{}\n{e:#}", tr("Update fehlgeschlagen:", "Update failed:")),
                            true,
                        ),
                    }
                } else if silent {
                    update_cfg(|c| c.skipped_version = info.version.clone());
                }
            }
            Ok(None) => {
                if !silent {
                    win::message(
                        &format!(
                            "{} ({APP_VERSION}).",
                            tr(
                                "Sie verwenden die neueste Version",
                                "You are using the latest version"
                            )
                        ),
                        false,
                    );
                }
            }
            Err(e) => {
                crate::log(&format!("Update-Prüfung: {e:#}"));
                if !silent {
                    win::message(
                        &format!(
                            "{}\n{e:#}",
                            tr("Update-Prüfung fehlgeschlagen:", "Update check failed:")
                        ),
                        true,
                    );
                }
            }
        }
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(st) = STATE.get() {
        if st.taskbar_created != 0 && msg == st.taskbar_created {
            add_icon(hwnd); // Explorer wurde neu gestartet
            return 0;
        }
    }
    match msg {
        WM_TRAY => {
            match (lp as u32) & 0xFFFF {
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                WM_LBUTTONDBLCLK => handle_command(ID_HELP),
                _ => {}
            }
            0
        }
        WM_NOTICE => {
            let notice = Box::from_raw(lp as *mut Notice);
            balloon(hwnd, &notice);
            0
        }
        WM_APP_QUIT => {
            remove_icon(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn create_window() -> Option<HWND> {
    unsafe {
        let hinst = GetModuleHandleW(null());
        let class = wide(CLASS);
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = hinst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let title = wide(APP_NAME);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            None
        } else {
            Some(hwnd)
        }
    }
}

pub fn run(after_update: bool) -> i32 {
    let cfg = Arc::new(Mutex::new(config::load()));
    crate::lang::set(&cfg.lock().unwrap().language);
    let port = cfg.lock().unwrap().port;
    let wait = if after_update {
        Duration::from_secs(20)
    } else {
        Duration::ZERO
    };
    if !single_instance(wait) {
        // Läuft schon (z. B. erneut über das Startmenü gestartet): Einrichtungsseite öffnen
        win::open(&format!("http://127.0.0.1:{port}/"));
        return 0;
    }
    crate::log(&format!("{APP_NAME} {APP_VERSION} gestartet"));

    // Port belegen – nach einem Update kann der alte Prozess ihn noch kurz halten
    let deadline = Instant::now() + Duration::from_secs(if after_update { 15 } else { 3 });
    let (server, listener) = loop {
        match Server::bind(cfg.clone()) {
            Ok(x) => break x,
            Err(e) if Instant::now() < deadline => {
                let _ = e;
                thread::sleep(Duration::from_millis(500));
            }
            Err(e) => {
                crate::log(&format!("{e:#}"));
                win::message(
                    &if crate::lang::english() {
                        format!(
                            "Subathon-Tool cannot start: port {port} is already in use.\n\n\
                             You can enter a different port in this file (\"port\"):\n{}",
                            config::config_file().display()
                        )
                    } else {
                        format!(
                            "Das Subathon-Tool kann nicht starten: Port {port} ist bereits belegt.\n\n\
                             Sie können einen anderen Port in dieser Datei eintragen (\"port\"):\n{}",
                            config::config_file().display()
                        )
                    },
                    true,
                );
                return 1;
            }
        }
    };
    let base_url = server.base_url();
    thread::spawn(move || server.run(listener));

    // Beim allerersten Start gibt es noch keine config.json: anlegen und die Einrichtungsseite zeigen
    if !config::config_file().exists() {
        let _ = config::save(&cfg.lock().unwrap());
        win::open(&format!("{base_url}/"));
    }

    let _ = STATE.set(State {
        cfg: cfg.clone(),
        base_url: base_url.clone(),
        icon: load_icon() as usize,
        taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
    });

    let Some(hwnd) = create_window() else {
        win::message(
            tr(
                "Das Symbol im Infobereich konnte nicht erstellt werden.",
                "The notification area icon could not be created.",
            ),
            true,
        );
        return 1;
    };
    HWND_VAL.store(hwnd as usize, Ordering::Relaxed);
    add_icon(hwnd);

    {
        let auto = cfg.lock().unwrap().auto_update_check;
        thread::spawn(move || {
            if after_update {
                let text = if crate::lang::english() {
                    format!("Updated to version {APP_VERSION}.")
                } else {
                    format!("Auf Version {APP_VERSION} aktualisiert.")
                };
                notice(APP_NAME, &text, false);
            } else if auto && APP_VERSION != "0.0.0" {
                thread::sleep(Duration::from_secs(8)); // Start nicht ausbremsen
                update_check(true);
            }
        });
    }

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    crate::log("Beendet.");
    0
}
