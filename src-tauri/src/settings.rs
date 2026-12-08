use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime, Theme, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::{
    badge,
    i18n::{self, pick, Lang},
    icon, menu, notify, themes,
    webview::{self, SETTINGS_WINDOW},
    MAIN_WINDOW,
};

/// MessDesk's own preferences. Account settings (active status, sounds, dark
/// mode) stay in Facebook's Preferences, which sync with the phone app.
/// A setting missing from the saved file takes its value from `default()`,
/// while one saved as null stays none: Messenger's own look, once chosen,
/// isn't replaced by the default theme.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// When launched at login, stay in the tray instead of opening the window.
    pub start_hidden: bool,
    pub notifications: bool,
    /// Show the sender and text; otherwise just "New message".
    pub notification_preview: bool,
    /// Locking by hand (tray, Ctrl+L/⌘L, Settings) takes the notifications already
    /// shown out of Action Center / Notification Center.
    pub clear_notifications_on_lock: bool,
    /// The same when MessDesk locks on its own: unused for a while, or at start.
    pub clear_notifications_on_auto_lock: bool,
    pub badge: bool,
    /// Closing the window keeps MessDesk running; otherwise it quits.
    pub close_to_tray: bool,
    pub zoom: f64,
    /// Turn on Facebook's WebKit path for calls in encrypted chats (macOS).
    pub mac_calls: bool,
    /// Don't let people see that you're typing.
    pub block_typing: bool,
    /// Show initials in place of people's pictures.
    pub hide_avatars: bool,
    /// Mask message text, names and media, for screenshots and screen sharing.
    pub redact_mode: bool,
    /// Fields check spelling. It knows only the system's languages: on a
    /// Windows set up in English nearly every Vietnamese word is underlined.
    pub spell_check: bool,
    /// Messenger's dark mode as last reported (ENABLED, DISABLED, USE_SYSTEM),
    /// so MessDesk starts in the right colours before the page has loaded.
    pub messenger_dark_mode: Option<String>,
    /// The chosen theme (see themes.rs); none shows Messenger as it is. This
    /// fork starts with Zalo's.
    pub theme: Option<String>,
    /// The app's icon shows the theme's (see icon.rs).
    pub theme_icon: bool,
    /// The name on MessDesk's windows, tray and notifications; none is "MessDesk".
    pub app_name: Option<String>,
    /// The font Messenger's text is set in, over the theme's; none keeps
    /// Facebook's (or the theme's). Several can be given, comma-separated.
    pub font: Option<String>,
    /// A picture chosen in Settings is the app's icon (see icon.rs).
    pub custom_icon: bool,
    /// Widths the panes were dragged to; none keeps Facebook's.
    pub pane_widths: PaneWidths,
    /// Show pinned chats at the top of the inbox list (opt-in, off by default).
    pub show_pinned_chats: bool,
    /// Per-account local pinned-chat overrides (numeric thread IDs only),
    /// merged in the page with Messenger's server-synced mobile pins.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub pinned_chats: BTreeMap<String, AccountPinnedChats>,
    /// MessDesk's own language, "en" or "vi"; none follows the system (i18n.rs).
    pub language: Option<String>,
    /// Keys that show MessDesk from any app, or hide it when it's in front, as
    /// the global shortcut plugin reads them ("CmdOrCtrl+Alt+M"); none is off.
    pub global_shortcut: Option<String>,
}

/// In CSS pixels. Set by the page (set_pane_widths), not the Settings window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PaneWidths {
    /// The chat list.
    pub list: Option<u32>,
    /// The chat's details, beside the messages.
    pub details: Option<u32>,
}

/// Local pinned-chat overrides for one Facebook account (set_pinned_chats).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AccountPinnedChats {
    /// Locally pinned thread IDs (this device only).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pinned: Vec<String>,
    /// Server-pinned thread IDs hidden locally on this device.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<String>,
    /// Custom display order when pinned chats were reordered on this device.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}

const MAX_PINNED_CHATS: usize = 50;
const MAX_PINNED_ORDER: usize = 100;
const MAX_PINNED_ACCOUNTS: usize = 10;

fn valid_numeric_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32 && value.bytes().all(|b| b.is_ascii_digit())
}

fn sanitize_ids(ids: Vec<String>, limit: usize) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in ids {
        if out.len() >= limit {
            break;
        }
        if valid_numeric_id(&id) && seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}

fn sanitize_pinned_chats(chats: AccountPinnedChats) -> AccountPinnedChats {
    let hidden = sanitize_ids(chats.hidden, MAX_PINNED_CHATS);
    let hidden_set: HashSet<&str> = hidden.iter().map(String::as_str).collect();
    let pinned: Vec<String> = sanitize_ids(chats.pinned, MAX_PINNED_CHATS)
        .into_iter()
        .filter(|id| !hidden_set.contains(id.as_str()))
        .collect();
    let order: Vec<String> = sanitize_ids(chats.order, MAX_PINNED_ORDER)
        .into_iter()
        .filter(|id| !hidden_set.contains(id.as_str()))
        .collect();
    AccountPinnedChats { pinned, hidden, order }
}

fn update_account_pins(
    map: &mut BTreeMap<String, AccountPinnedChats>,
    account: String,
    chats: AccountPinnedChats,
) -> Result<bool, String> {
    if !valid_numeric_id(&account) || account == "0" {
        return Err("invalid account id".into());
    }
    let chats = sanitize_pinned_chats(chats);
    let empty = chats.pinned.is_empty() && chats.hidden.is_empty() && chats.order.is_empty();
    let existing = map.get(&account);
    if (empty && existing.is_none()) || (!empty && existing == Some(&chats)) {
        return Ok(false);
    }
    if empty {
        map.remove(&account);
    } else {
        if !map.contains_key(&account) && map.len() >= MAX_PINNED_ACCOUNTS {
            return Err("pinned accounts limit reached".into());
        }
        map.insert(account, chats);
    }
    Ok(true)
}

fn is_facebook_cookie_domain(domain: Option<&str>) -> bool {
    let Some(domain) = domain else { return false };
    let host = domain.trim_start_matches('.').to_ascii_lowercase();
    host == "facebook.com" || host.ends_with(".facebook.com")
}

pub(crate) fn logged_in_account<R: Runtime>(window: &WebviewWindow<R>) -> Result<Option<String>, String> {
    let cookies = window.cookies().map_err(|err| err.to_string())?;
    Ok(cookies.into_iter().find_map(|c| {
        (c.name() == "c_user"
            && is_facebook_cookie_domain(c.domain())
            && valid_numeric_id(c.value())
            && c.value() != "0")
            .then(|| c.value().to_string())
    }))
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_hidden: false,
            notifications: true,
            notification_preview: true,
            clear_notifications_on_lock: true,
            clear_notifications_on_auto_lock: true,
            badge: true,
            close_to_tray: true,
            zoom: 1.0,
            mac_calls: true,
            block_typing: false,
            hide_avatars: false,
            redact_mode: false,
            spell_check: false,
            messenger_dark_mode: None,
            theme: Some("zalo".into()),
            theme_icon: true,
            app_name: None,
            font: None,
            custom_icon: false,
            pane_widths: PaneWidths::default(),
            show_pinned_chats: false,
            pinned_chats: BTreeMap::new(),
            language: None,
            global_shortcut: Some(DEFAULT_SHORTCUT.into()),
        }
    }
}

impl Settings {
    pub fn app_name(&self) -> &str {
        self.app_name.as_deref().map(str::trim).filter(|name| !name.is_empty()).unwrap_or("MessDesk")
    }

    pub fn font(&self) -> Option<&str> {
        self.font.as_deref().map(str::trim).filter(|font| !font.is_empty())
    }
}

pub struct SettingsState(Mutex<Settings>);

/// Messenger's own Preferences, which belong to the account. The page reports
/// them (sync_messenger_prefs) so the Settings window can show them.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessengerPrefs {
    sounds_on: bool,
    active_status_on: Option<bool>,
    /// Seconds since 1970 when Do Not Disturb ends: 0 when off, -1 until turned off.
    mute_until: i64,
    /// ENABLED, DISABLED or USE_SYSTEM.
    dark_mode: String,
}

#[derive(Default)]
pub struct MessengerPrefsState(Mutex<Option<MessengerPrefs>>);

/// What the Settings window shows: the saved settings plus live system state.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    #[serde(flatten)]
    settings: Settings,
    launch_at_login: bool,
    platform: &'static str,
    /// The language the window speaks: the chosen one, or the system's.
    lang: Lang,
    /// None until the page has read them, or when logged out.
    messenger: Option<MessengerPrefs>,
    /// Why the Show MessDesk shortcut couldn't be set (another app has the keys).
    global_shortcut_error: Option<String>,
}

pub fn init<R: Runtime>(app: &AppHandle<R>) -> Settings {
    let settings = settings_path(app).map_or_else(Settings::default, |path| load(&path));
    app.manage(SettingsState(Mutex::new(Settings::clone(&settings))));
    app.manage(MessengerPrefsState::default());
    settings
}

pub fn current<R: Runtime>(app: &AppHandle<R>) -> Settings {
    app.state::<SettingsState>().0.lock().unwrap().clone()
}

#[tauri::command]
pub fn get_settings<R: Runtime>(app: AppHandle<R>) -> SettingsView {
    view(&app, current(&app))
}

#[tauri::command]
pub fn update_settings<R: Runtime>(
    app: AppHandle<R>,
    settings: Settings,
    launch_at_login: bool,
) -> Result<SettingsView, String> {
    let previous = current(&app);
    let autostart = app.autolaunch();
    if opens_at_login(&app) != launch_at_login {
        let result = if launch_at_login { autostart.enable() } else { autostart.disable() };
        result.map_err(|err| match Lang::from_setting(settings.language.as_deref()) {
            Lang::En => format!("could not change Open at Login: {err}"),
            Lang::Vi => format!("Không đổi được mục Mở khi đăng nhập: {err}"),
        })?;
    }

    let settings = change(&app, |current| {
        // Kept by the page and the icon commands, not edited in the Settings window.
        let kept = (
            current.messenger_dark_mode.take(),
            std::mem::take(&mut current.pane_widths),
            std::mem::take(&mut current.pinned_chats),
            current.custom_icon,
        );
        *current = settings;
        (current.messenger_dark_mode, current.pane_widths, current.pinned_chats, current.custom_icon) = kept;
    })?;

    if settings.theme != previous.theme || settings.theme_icon != previous.theme_icon {
        icon::apply(&app);
    }
    if settings.app_name() != previous.app_name() {
        apply_app_name(&app, settings.app_name());
    }
    if settings.global_shortcut != previous.global_shortcut {
        apply_global_shortcut(&app, settings.global_shortcut.as_deref());
    }
    let lang = Lang::from_setting(settings.language.as_deref());
    let language_changed = lang != Lang::from_setting(previous.language.as_deref());
    if language_changed {
        if let Err(err) = menu::apply_language(&app, lang) {
            eprintln!("could not change the menus' language: {err}");
        }
        notify::apply_language(lang);
        if let Some(window) = app.get_webview_window(SETTINGS_WINDOW) {
            let _ = window.set_title(webview::settings_title(lang));
        }
    }
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        if settings.zoom != previous.zoom {
            let _ = window.set_zoom(settings.zoom);
        }
        // The tray's tooltip holds the name and, in the language, the count.
        if settings.badge != previous.badge || settings.app_name != previous.app_name || language_changed {
            badge::refresh(&window);
        }
        if settings.block_typing != previous.block_typing
            || settings.hide_avatars != previous.hide_avatars
            || settings.redact_mode != previous.redact_mode
            || settings.spell_check != previous.spell_check
            || settings.theme != previous.theme
            || settings.font() != previous.font()
            || language_changed
        {
            let _ = window.eval(page_settings_script(&app, &settings));
        }
        if settings.mac_calls != previous.mac_calls {
            // The call gate is patched as Facebook loads, so reload to apply
            // it; the page's settings from when the window opened are older,
            // so this one value goes to the reload through localStorage.
            let _ = window.eval(format!(
                "try {{ localStorage.setItem('messdesk.macCalls', '{}'); }} catch {{}} location.reload();",
                if settings.mac_calls { "1" } else { "0" }
            ));
        }
        if settings.show_pinned_chats != previous.show_pinned_chats {
            let _ = window.eval(format!(
                "try {{ localStorage.setItem('messdesk.showPinnedChats', '{}'); }} catch {{}} location.reload();",
                if settings.show_pinned_chats { "1" } else { "0" }
            ));
        }
    }
    Ok(view(&app, settings))
}

/// Whether Messenger's sounds are on, as the page last said (on until it has).
pub fn messenger_sounds_on<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<MessengerPrefsState>().0.lock().unwrap().as_ref().map_or(true, |prefs| prefs.sounds_on)
}

/// Called by inject.js with Messenger's Preferences, which the phone app or
/// Messenger's own dialog may have changed.
#[tauri::command]
pub fn sync_messenger_prefs<R: Runtime>(app: AppHandle<R>, prefs: MessengerPrefs) -> Result<(), String> {
    // From the page, which may send anything, and saved in settings.json: a
    // value of any length would make that file as long.
    if prefs.dark_mode.len() > 32 {
        return Err("dark mode too long".into());
    }
    let previous = app.state::<MessengerPrefsState>().0.lock().unwrap().replace(prefs.clone());
    if !matches!(previous, Some(previous) if previous.dark_mode == prefs.dark_mode) {
        // MessDesk's windows (Settings, title bars, menus) look like Messenger.
        app.set_theme(messenger_theme(Some(&prefs.dark_mode)));
    }
    if current(&app).messenger_dark_mode.as_deref() == Some(prefs.dark_mode.as_str()) {
        return Ok(());
    }
    change(&app, |settings| settings.messenger_dark_mode = Some(prefs.dark_mode)).map(drop)
}

/// Called by inject.js when a pane has been dragged to a new width.
#[tauri::command]
pub fn set_pane_widths<R: Runtime>(app: AppHandle<R>, widths: PaneWidths) -> Result<(), String> {
    if current(&app).pane_widths == widths {
        return Ok(());
    }
    change(&app, |settings| settings.pane_widths = widths).map(drop)
}

/// Returns local pinned-chat overrides for the currently logged-in account only.
#[tauri::command]
pub async fn get_pinned_chats<R: Runtime>(
    app: AppHandle<R>,
    window: WebviewWindow<R>,
) -> Result<AccountPinnedChats, String> {
    if window.label() != MAIN_WINDOW {
        return Err("unauthorized window".into());
    }
    let settings = current(&app);
    if !settings.show_pinned_chats {
        return Ok(AccountPinnedChats::default());
    }
    let Some(account) = logged_in_account(&window)? else {
        return Ok(AccountPinnedChats::default());
    };
    Ok(settings.pinned_chats.get(&account).cloned().unwrap_or_default())
}

/// Called by inject.js when local pinned-chat overrides change for the logged-in account.
#[tauri::command]
pub async fn set_pinned_chats<R: Runtime>(
    app: AppHandle<R>,
    window: WebviewWindow<R>,
    chats: AccountPinnedChats,
) -> Result<(), String> {
    if window.label() != MAIN_WINDOW {
        return Err("unauthorized window".into());
    }
    if !current(&app).show_pinned_chats {
        return Err("pinned chats disabled".into());
    }
    let Some(account) = logged_in_account(&window)? else {
        return Err("not logged in".into());
    };
    let state = app.state::<SettingsState>();
    let mut settings = state.0.lock().unwrap();
    if !settings.show_pinned_chats {
        return Err("pinned chats disabled".into());
    }
    let mut next = settings.clone();
    if !update_account_pins(&mut next.pinned_chats, account, chats)? {
        return Ok(());
    }
    save(&app, &next)?;
    *settings = next;
    Ok(())
}

/// The window theme for Messenger's dark mode setting; None follows the system.
pub fn messenger_theme(dark_mode: Option<&str>) -> Option<Theme> {
    match dark_mode? {
        "ENABLED" => Some(Theme::Dark),
        "USE_SYSTEM" => None,
        _ => Some(Theme::Light),
    }
}

/// Changes one of Messenger's Preferences from the Settings window: soundsOn,
/// darkMode or muteFor (milliseconds, -1 until turned off, 0 to turn it off).
#[tauri::command]
pub fn set_messenger_pref<R: Runtime>(app: AppHandle<R>, name: String, value: serde_json::Value) -> Result<(), String> {
    let window = app
        .get_webview_window(MAIN_WINDOW)
        .ok_or_else(|| pick(i18n::current(&app), "MessDesk's window is closed", "Cửa sổ MessDesk đang đóng"))?;
    if let ("darkMode", Some(mode)) = (name.as_str(), value.as_str()) {
        // Recolour MessDesk's windows together with the page, not after it reports.
        app.set_theme(messenger_theme(Some(mode)));
    }
    let call = serde_json::to_string(&(name, value)).expect("JSON serializes");
    window
        .eval(format!("window.__messdeskSetMessengerPref?.(...{call});"))
        .map_err(|err| err.to_string())
}

/// Opens Messenger's own Preferences in MessDesk's window, or its Active Status
/// page, for what the Settings window leaves to it.
#[tauri::command]
pub fn open_messenger_preferences<R: Runtime>(app: AppHandle<R>, section: Option<String>) {
    crate::show_main_window(&app);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let section = serde_json::to_string(&section).expect("JSON serializes");
        let _ = window.eval(format!("window.__messdeskOpenMessengerPreferences?.({section});"));
    }
}

/// Text sizes, as the Settings window lists them and View → Zoom steps through.
const ZOOM_STEPS: [f64; 11] = [0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];

/// The View menu's Zoom In (1), Zoom Out (-1) and Actual Size (0).
pub fn zoom_by<R: Runtime>(app: &AppHandle<R>, step: i32) {
    let now = current(app).zoom;
    let nearest = (0..ZOOM_STEPS.len())
        .min_by(|&a, &b| (ZOOM_STEPS[a] - now).abs().total_cmp(&(ZOOM_STEPS[b] - now).abs()))
        .unwrap_or(0);
    let zoom = match step {
        0 => 1.0,
        _ => ZOOM_STEPS[nearest.saturating_add_signed(step as isize).min(ZOOM_STEPS.len() - 1)],
    };
    if zoom == now {
        return;
    }
    if let Err(err) = change(app, |settings| settings.zoom = zoom) {
        eprintln!("could not save the text size: {err}");
    }
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.set_zoom(zoom);
    }
}

/// The settings inject.js works with. Facebook clears localStorage keys it
/// doesn't know within seconds, so they reach the page from here: in the
/// window's initialization script, and again after every page load.
pub fn page_settings<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> String {
    serde_json::json!({
        "macCalls": settings.mac_calls,
        "blockTyping": settings.block_typing,
        "hideAvatars": settings.hide_avatars,
        "redactMode": settings.redact_mode,
        "spellCheck": settings.spell_check,
        "theme": themes::for_page(app, settings.theme.as_deref()),
        "font": settings.font(),
        // The added files of that font (Settings › Font › Add…).
        "fontFaces": crate::fonts::faces_for(app, settings.font()),
        "paneWidths": settings.pane_widths,
        "showPinnedChats": settings.show_pinned_chats,
        // For the notifications the page writes itself.
        "lang": Lang::from_setting(settings.language.as_deref()),
    })
    .to_string()
}

/// Hands the current settings to the loaded page.
pub fn page_settings_script<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> String {
    format!("window.__messdeskApplySettings?.({});", page_settings(app, settings))
}

/// Goes back to Messenger's own look (the theme was removed).
pub fn clear_theme<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    change(app, |settings| settings.theme = None)?;
    icon::apply(app);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.eval(page_settings_script(app, &current(app)));
    }
    Ok(())
}

/// Called by the icon commands (icon.rs), which keep the picture itself.
pub fn set_custom_icon<R: Runtime>(app: &AppHandle<R>, on: bool) -> Result<(), String> {
    change(app, |settings| settings.custom_icon = on).map(drop)
}

/// Renames MessDesk's open windows and tray icon, and on Windows the name at the
/// top of its notifications; the Dock, the menu bar and the Start menu keep
/// the name it was installed with, and so do macOS's notifications.
fn apply_app_name<R: Runtime>(app: &AppHandle<R>, name: &str) {
    for (label, window) in app.webview_windows() {
        if label != SETTINGS_WINDOW {
            let _ = window.set_title(name);
        }
    }
    menu::set_tooltip(app, name);
    #[cfg(windows)]
    crate::notify::name_app_id(app, name);
}

/// Changes the settings and saves them. The lock is held from reading to
/// saving, so changes made at the same time (by the page and the Settings
/// window) don't undo each other, and the settings stay as they were when
/// they can't be saved.
fn change<R: Runtime>(app: &AppHandle<R>, edit: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
    let state = app.state::<SettingsState>();
    let mut settings = state.0.lock().unwrap();
    let mut next = settings.clone();
    edit(&mut next);
    save(app, &next)?;
    *settings = next.clone();
    Ok(next)
}

fn view<R: Runtime>(app: &AppHandle<R>, settings: Settings) -> SettingsView {
    SettingsView {
        lang: Lang::from_setting(settings.language.as_deref()),
        settings,
        launch_at_login: opens_at_login(app),
        platform: std::env::consts::OS,
        messenger: app.state::<MessengerPrefsState>().0.lock().unwrap().clone(),
        global_shortcut_error: SHORTCUT_ERROR.lock().unwrap().clone(),
    }
}

/// Whether MessDesk opens at login. On Windows, Task Manager › Startup can turn
/// it off and leave it listed; turning it on here again (enable) marks it
/// allowed there too.
fn opens_at_login<R: Runtime>(app: &AppHandle<R>) -> bool {
    let enabled = app.autolaunch().is_enabled().unwrap_or(false);
    #[cfg(windows)]
    let enabled = enabled && !startup_disabled(&app.package_info().name);
    enabled
}

/// Open at Login stores the app's path, which ended in fmess.exe before the app
/// was renamed MessDesk; the installer then removed that file. Point the entry
/// at this copy. Only the installed app does it, and only while the entry
/// still names fmess.exe, so a portable copy or a development build never takes
/// it over. Left alone when it is off, also in Task Manager, since enable would
/// turn it back on.
// ponytail: Windows only; macOS and Linux login items name the old binary too, add when someone runs the fork there.
pub fn refresh_login_item<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(windows)]
    if !cfg!(debug_assertions)
        && !crate::update::PORTABLE
        && login_item_command(&app.package_info().name).is_some_and(|command| names_old_exe(&command))
        && opens_at_login(app)
    {
        let _ = app.autolaunch().enable();
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Whether a login item's command line starts the app by its old name.
#[cfg_attr(not(windows), allow(dead_code))]
fn names_old_exe(command: &str) -> bool {
    command.to_ascii_lowercase().contains(r"\fmess.exe")
}

/// The command line of the login item `name` in HKCU\...\Run, as the
/// autostart plugin wrote it.
#[cfg(windows)]
fn login_item_command(name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};

    let wide = |text: &str| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let value = wide(name);
    let mut text = [0u16; 1024];
    let mut len = std::mem::size_of_val(&text) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            text.as_mut_ptr().cast(),
            &mut len,
        )
    };
    // len counts bytes, the closing NUL included.
    let units = (len as usize / 2).saturating_sub(1).min(text.len());
    (status == 0).then(|| String::from_utf16_lossy(&text[..units]))
}

/// Whether Task Manager › Startup has turned off the login item `name`, as
/// the autostart plugin names it. auto-launch guesses this from the time
/// Task Manager writes, which other tools leave out.
#[cfg(windows)]
fn startup_disabled(name: &str) -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_BINARY};

    let wide = |text: &str| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
    let value = wide(name);
    let mut bytes = [0u8; 64];
    let mut len = bytes.len() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_BINARY,
            std::ptr::null_mut(),
            bytes.as_mut_ptr().cast(),
            &mut len,
        )
    };
    status == 0 && startup_flag_disabled(&bytes[..(len as usize).min(bytes.len())])
}

/// Task Manager writes 02 and zeros when a login item is on, 03 and the time
/// it was turned off when it is off: Windows skips the item when the first
/// byte is odd.
#[cfg_attr(not(windows), allow(dead_code))]
fn startup_flag_disabled(bytes: &[u8]) -> bool {
    bytes.first().is_some_and(|flag| flag & 1 == 1)
}

/// The Show MessDesk shortcut a fresh install has: Ctrl+Alt+M, ⌘⌥M on a Mac.
/// Not Ctrl+Shift+M: a global shortcut takes the keys from every app, and
/// Teams (mute), Chrome/Edge (profiles) and VS Code (Problems) use that one.
const DEFAULT_SHORTCUT: &str = "CmdOrCtrl+Alt+M";

/// Why the shortcut last couldn't be set; none when it was, or is off.
static SHORTCUT_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Sets the Show MessDesk shortcut (main.rs handles it), or none. Another app
/// may hold the keys already: MessDesk then runs without it and Settings says so.
pub fn apply_global_shortcut<R: Runtime>(app: &AppHandle<R>, keys: Option<&str>) {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let error = keys.and_then(|keys| shortcuts.register(keys).err()).map(|err| err.to_string());
    if let Some(err) = &error {
        eprintln!("could not set the shortcut {keys:?}: {err}");
    }
    *SHORTCUT_ERROR.lock().unwrap() = error;
}

/// Errors are in the language of the settings being saved: `change` holds
/// the settings' lock, so `i18n::current` can't be asked here.
fn save<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Result<(), String> {
    let lang = Lang::from_setting(settings.language.as_deref());
    let path = settings_path(app).ok_or(pick(lang, "no config directory", "Không tìm thấy thư mục cài đặt"))?;
    let json = serde_json::to_vec_pretty(settings).expect("settings serialize to JSON");
    write_whole(&path, &json).map_err(|err| match lang {
        Lang::En => format!("could not save settings to {}: {err}", path.display()),
        Lang::Vi => format!("Không lưu được cài đặt vào {}: {err}", path.display()),
    })
}

/// Writes the file beside itself, then moves it over the old one: if MessDesk
/// stops halfway, the old file is still whole (moving replaces the file on
/// Windows too).
pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension("json.tmp");
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    let mut file = fs::File::create(&temporary)?;
    file.write_all(bytes)?;
    // On disk before the move: otherwise a power cut can leave the moved file
    // full of zeros (a lock.json no password opens).
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)
}

/// The saved settings, or the defaults. The page saves soon after it loads,
/// so a settings.json that can't be used is copied aside first (to
/// settings.json.bad) rather than lost. A read can fail for a moment at login
/// (an antivirus or backup holding the file), so it is tried again.
fn load(path: &Path) -> Settings {
    let mut tries = 0;
    let problem = loop {
        match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(settings) => return settings,
                Err(err) => break err.to_string(),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Settings::default(),
            Err(err) if tries == 2 => break err.to_string(),
            Err(_) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
    };
    let aside = path.with_extension("json.bad");
    eprintln!("could not use {}: {problem}; starting from the defaults", path.display());
    if let Err(err) = fs::copy(path, &aside) {
        eprintln!("could not keep a copy at {}: {err}", aside.display());
    }
    Settings::default()
}

fn settings_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    let dir = app.path().app_config_dir().ok()?;
    Some(dir.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_settings_whole() {
        let dir = std::env::temp_dir().join(format!("messdesk-settings-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        write_whole(&path, b"{\"zoom\": 1.0}").unwrap();
        write_whole(&path, b"{\"zoom\": 1.25}").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"zoom\": 1.25}");
        assert!(!path.with_extension("json.tmp").exists(), "the temporary file is left behind");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keeps_a_settings_file_it_cannot_use() {
        let dir = std::env::temp_dir().join(format!("messdesk-load-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(load(&path).zoom, Settings::default().zoom, "no file: the defaults");
        write_whole(&path, b"{\"zoom\": 1.25}").unwrap();
        assert_eq!(load(&path).zoom, 1.25);
        write_whole(&path, b"\0\0\0\0").unwrap();
        assert_eq!(load(&path).zoom, Settings::default().zoom);
        assert_eq!(fs::read(path.with_extension("json.bad")).unwrap(), b"\0\0\0\0", "the file is kept aside");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sanitizes_and_caps_pinned_chats() {
        let cleaned = sanitize_pinned_chats(AccountPinnedChats {
            pinned: vec!["123".into(), "123".into(), "abc".into(), "".into(), "456".into(), "789".into()],
            hidden: vec!["456".into(), "456".into(), "bad!".into()],
            order: vec!["789".into(), "456".into(), "123".into(), "789".into()],
        });
        assert_eq!(cleaned.pinned, vec!["123", "789"]);
        assert_eq!(cleaned.hidden, vec!["456"]);
        assert_eq!(cleaned.order, vec!["789", "123"]);

        let many: Vec<String> = (1..=80).map(|n| n.to_string()).collect();
        let capped = sanitize_pinned_chats(AccountPinnedChats { pinned: many, hidden: vec![], order: vec![] });
        assert_eq!(capped.pinned.len(), MAX_PINNED_CHATS);

        let mut accounts = BTreeMap::new();
        for n in 1..=MAX_PINNED_ACCOUNTS {
            assert_eq!(
                update_account_pins(&mut accounts, n.to_string(), AccountPinnedChats { pinned: vec!["1".into()], ..Default::default() }),
                Ok(true)
            );
        }
        assert!(update_account_pins(
            &mut accounts,
            "999".into(),
            AccountPinnedChats { pinned: vec!["1".into()], ..Default::default() }
        )
        .is_err());
        // Updating an existing account or clearing it still works at the cap.
        assert_eq!(
            update_account_pins(&mut accounts, "1".into(), AccountPinnedChats { pinned: vec!["2".into()], ..Default::default() }),
            Ok(true)
        );
        assert_eq!(update_account_pins(&mut accounts, "1".into(), AccountPinnedChats::default()), Ok(true));
        assert_eq!(accounts.len(), MAX_PINNED_ACCOUNTS - 1);

        assert!(is_facebook_cookie_domain(Some(".facebook.com")));
        assert!(is_facebook_cookie_domain(Some("www.facebook.com")));
        assert!(is_facebook_cookie_domain(Some("facebook.com")));
        assert!(!is_facebook_cookie_domain(Some("evilfacebook.com")));
        assert!(!is_facebook_cookie_domain(None));

        let parsed: Settings = serde_json::from_str("{\"zoom\": 1.0}").unwrap();
        assert!(!parsed.show_pinned_chats);
        assert!(parsed.pinned_chats.is_empty());
    }

    #[test]
    fn starts_zalo_first_but_keeps_saved_choices() {
        // A fresh install, or a file from before these settings.
        let fresh: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(fresh.theme.as_deref(), Some("zalo"));
        assert!(fresh.theme_icon);
        assert!(!fresh.spell_check);
        assert_eq!(fresh.language, None);
        assert_eq!(fresh.global_shortcut.as_deref(), Some(DEFAULT_SHORTCUT));

        // Messenger's look and no shortcut, once chosen and saved, stay so.
        let chosen = Settings { theme: None, global_shortcut: None, spell_check: true, ..Settings::default() };
        let saved: Settings = serde_json::from_slice(&serde_json::to_vec(&chosen).unwrap()).unwrap();
        assert_eq!(saved.theme, None);
        assert_eq!(saved.global_shortcut, None);
        assert!(saved.spell_check);
    }

    #[test]
    fn spots_a_login_item_for_the_old_exe() {
        assert!(names_old_exe(r#""C:\Users\a\AppData\Local\MessDesk\fmess.exe" --autostart"#));
        assert!(names_old_exe(r"C:\Users\a\AppData\Local\MessDesk\FMESS.EXE --autostart"));
        assert!(!names_old_exe(r#""C:\Users\a\AppData\Local\MessDesk\messdesk.exe" --autostart"#));
    }

    #[test]
    fn reads_task_managers_startup_flag() {
        assert!(!startup_flag_disabled(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(startup_flag_disabled(&[0x03, 0, 0, 0, 0x9a, 0x3b, 0x1e, 0x2c, 0x61, 0x4b, 0xdb, 0x01]));
        // Off even without the time, which auto-launch goes by.
        assert!(startup_flag_disabled(&[0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(!startup_flag_disabled(&[]));
    }
}
