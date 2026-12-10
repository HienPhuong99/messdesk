//! App lock: a password asked when MessDesk starts and after it has gone
//! unused for a while, like a phone's lock screen.
//!
//! The password is taken only in local windows (lock.html, Settings), never in
//! the Messenger page: anything that page may call, Facebook's own scripts may
//! call too. Locking hides every window that shows chats; while locked, every
//! way back in (tray, shortcut, menus, notifications, a second launch) shows
//! the lock window instead, and a chat window that still comes forward is
//! hidden again (`on_focus`).

use std::{
    fs, io,
    num::NonZeroU32,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use ring::{
    pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder, Window};

use crate::{
    i18n::{self, pick, Lang},
    icon, settings,
    webview::{self, POPUP_PREFIX, SETTINGS_WINDOW},
    MAIN_WINDOW,
};

pub const LOCK_WINDOW: &str = "lock";
const ITERATIONS: u32 = 210_000;
const DEFAULT_TIMEOUT_SECS: u64 = 300;
/// The password is a PIN of this many digits, typed into one box per digit.
const PIN_DIGITS: usize = 4;
/// Wrong passwords allowed before each try has to wait.
const FREE_TRIES: u32 = 5;

/// lock.json, beside settings.json. Kept out of `Settings` so the Settings
/// window, which reads and writes those whole, never sees or replaces it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Secret {
    salt: String,
    hash: String,
    iterations: u32,
    /// Lock after this long unused; 0 locks only at start and by hand.
    timeout_secs: u64,
    /// Wrong tries since the last right one, and until when (Unix seconds)
    /// the next one has to wait: saved, so quitting doesn't start them over.
    #[serde(default)]
    failures: u32,
    #[serde(default)]
    retry_at: u64,
    /// Set as a PIN: lock.html asks for it in one box per digit. Passwords
    /// set before PINs keep the single field, so they still open MessDesk.
    #[serde(default)]
    pin: bool,
}

struct Inner {
    secret: Option<Secret>,
    locked: bool,
    /// Wall-clock time, which goes on while the computer sleeps.
    last_activity: SystemTime,
    /// A password is being checked: one try at a time.
    checking: bool,
    /// Forgot password is signing out: no password is taken meanwhile.
    forgetting: bool,
    /// Popups the lock hid, shown again when it opens.
    hidden: Vec<String>,
}

pub struct LockState(Mutex<Inner>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockStatus {
    enabled: bool,
    pin: bool,
    timeout_secs: u64,
}

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let secret = read_secret(app);
    let locked = secret.is_some();
    app.manage(LockState(Mutex::new(Inner {
        secret,
        locked,
        last_activity: SystemTime::now(),
        checking: false,
        forgetting: false,
        hidden: Vec::new(),
    })));
    // What the last run's notifications said waits in Action Center.
    if locked {
        clear_notifications(app, How::Auto);
    }
    watch_idle(app.clone());
}

/// How MessDesk came to lock: by hand (tray, Ctrl+L/⌘L, Settings), or on its
/// own (unused for a while, or at start).
#[derive(Clone, Copy)]
pub enum How {
    ByHand,
    Auto,
}

/// Takes the notifications already shown away, when Settings asks for it.
fn clear_notifications<R: Runtime>(app: &AppHandle<R>, how: How) {
    let settings = settings::current(app);
    let wanted = match how {
        How::ByHand => settings.clear_notifications_on_lock,
        How::Auto => settings.clear_notifications_on_auto_lock,
    };
    if wanted {
        crate::notify::clear_all(app);
    }
}

/// The password set, if any. A lock.json that can't be read keeps MessDesk
/// locked, with no password that opens it (`broken_secret`) until it can be
/// read again, or Forgot password.
fn read_secret<R: Runtime>(app: &AppHandle<R>) -> Option<Secret> {
    match lock_path(app).map(fs::read) {
        Some(Ok(bytes)) => Some(serde_json::from_slice::<Secret>(&bytes).unwrap_or_else(|_| broken_secret())),
        Some(Err(err)) if err.kind() != io::ErrorKind::NotFound => Some(broken_secret()),
        _ => None,
    }
}

fn is_broken(secret: &Secret) -> bool {
    secret.hash.is_empty()
}

fn inner<R: Runtime>(app: &AppHandle<R>) -> std::sync::MutexGuard<'_, Inner> {
    app.state::<LockState>().inner().0.lock().unwrap_or_else(|err| err.into_inner())
}

pub fn is_locked<R: Runtime>(app: &AppHandle<R>) -> bool {
    inner(app).locked
}

fn touch<R: Runtime>(app: &AppHandle<R>) {
    inner(app).last_activity = SystemTime::now();
}

/// Every few seconds: lock once MessDesk has gone unused for the time chosen.
/// Typing, clicking, scrolling or moving the pointer in the chats counts
/// (report_activity). Call, photo and Settings windows report nothing: on
/// Windows input while one of MessDesk's windows is in front counts; on
/// other systems a call or Settings window in front does.
fn watch_idle<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let in_use = app.webview_windows().iter().any(|(label, window)| {
                let counted = if cfg!(windows) {
                    label != LOCK_WINDOW && recent_input()
                } else {
                    label.starts_with(POPUP_PREFIX) || label == SETTINGS_WINDOW
                };
                counted && window.is_focused().unwrap_or(false)
            });
            let due = {
                let mut inner = inner(&app);
                if in_use {
                    inner.last_activity = SystemTime::now();
                }
                // The clock was set back: count from now.
                let idle = inner.last_activity.elapsed().unwrap_or_else(|_| {
                    inner.last_activity = SystemTime::now();
                    Duration::ZERO
                });
                match &inner.secret {
                    Some(secret) if !inner.locked && secret.timeout_secs > 0 => idle >= Duration::from_secs(secret.timeout_secs),
                    _ => false,
                }
            };
            if due {
                lock(&app, How::Auto);
            }
        }
    });
}

/// Whether the keyboard or mouse was used in the last few seconds, anywhere.
#[cfg(windows)]
fn recent_input() -> bool {
    use windows_sys::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };
    let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: info is a valid LASTINPUTINFO with its size set.
    unsafe { GetLastInputInfo(&mut info) != 0 && GetTickCount().wrapping_sub(info.dwTime) < 10_000 }
}

#[cfg(not(windows))]
fn recent_input() -> bool {
    false
}

/// Hides every window with chats in it; the lock window comes up in their
/// place if any was on screen (from the tray it waits until asked for).
pub fn lock<R: Runtime>(app: &AppHandle<R>, how: How) {
    {
        let mut inner = inner(app);
        if inner.secret.is_none() || inner.locked {
            return;
        }
        inner.locked = true;
    }
    clear_notifications(app, how);
    let windows = app.webview_windows();
    // Minimized windows, and on macOS every window of a hidden app, count as
    // not visible but come back with a click.
    let open = windows.iter().any(|(label, window)| {
        label != LOCK_WINDOW && (window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false))
    });
    let focused = windows.iter().any(|(_, window)| window.is_focused().unwrap_or(false));
    if open && focused {
        // MessDesk is in front: the lock window opens before the others go,
        // so it gets the keyboard (Windows gives it to another app once
        // MessDesk has no window left). Nothing gets past locked meanwhile.
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            ensure_lock_window(&app, true);
            hide_chats(&app);
        });
        return;
    }
    hide_chats(app);
    // Not in front: the lock window doesn't take the keyboard from the app
    // the user went on to.
    if open {
        open_lock_window(app, false);
    }
}

fn hide_chats<R: Runtime>(app: &AppHandle<R>) {
    for (label, window) in app.webview_windows() {
        if label == SETTINGS_WINDOW {
            let _ = window.close();
        } else if label != LOCK_WINDOW {
            let _ = window.hide();
            if label.starts_with(POPUP_PREFIX) {
                remember(app, &label);
            }
        }
    }
}

fn remember<R: Runtime>(app: &AppHandle<R>, label: &str) {
    let mut inner = inner(app);
    if !inner.hidden.iter().any(|hidden| hidden == label) {
        inner.hidden.push(label.to_owned());
    }
}

/// Tray › Lock Now: locks, or opens Settings to set a password first.
pub fn lock_or_set_up<R: Runtime>(app: &AppHandle<R>) {
    if inner(app).secret.is_some() {
        lock(app, How::ByHand);
    } else {
        webview::open_settings_window(app);
    }
}

/// A window came forward. While locked, a window with chats in it may not:
/// it goes again and the lock window comes up (a taskbar click, Alt+Tab, or
/// any way in this file doesn't know about). Otherwise it counts as use.
pub fn on_focus<R: Runtime>(window: &Window<R>) {
    let app = window.app_handle();
    let label = window.label();
    if label == LOCK_WINDOW {
        return;
    }
    if !is_locked(app) {
        touch(app);
        return;
    }
    if label == SETTINGS_WINDOW {
        let _ = window.close();
    } else {
        let _ = window.hide();
        if label.starts_with(POPUP_PREFIX) {
            remember(app, label);
        }
    }
    show_lock_window(app);
}

/// A popup that came while locked: shown once the lock opens.
pub fn hold_back<R: Runtime>(app: &AppHandle<R>, label: &str) {
    remember(app, label);
    show_lock_window(app);
}

/// Brings the lock window up (the user asked for MessDesk).
pub fn show_lock_window<R: Runtime>(app: &AppHandle<R>) {
    open_lock_window(app, true);
}

/// The lock window is being built: one at a time, or a second would stay
/// behind after unlocking.
static BUILDING: AtomicBool = AtomicBool::new(false);

fn open_lock_window<R: Runtime>(app: &AppHandle<R>, focus: bool) {
    if app.get_webview_window(LOCK_WINDOW).is_some() {
        ensure_lock_window(app, focus);
        return;
    }
    // Built away from the main thread, as Settings is (webview.rs).
    let app = app.clone();
    tauri::async_runtime::spawn(async move { ensure_lock_window(&app, focus) });
}

/// Shows the lock window, building it if needed: never on the main thread.
fn ensure_lock_window<R: Runtime>(app: &AppHandle<R>, focus: bool) {
    if let Some(window) = app.get_webview_window(LOCK_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        if focus {
            let _ = window.set_focus();
        }
        return;
    }
    if BUILDING.swap(true, Ordering::AcqRel) {
        return;
    }
    {
        let lang = i18n::current(app);
        let builder = WebviewWindowBuilder::new(app, LOCK_WINDOW, WebviewUrl::App("lock.html".into()))
            .title(settings::current(app).app_name())
            .initialization_script(format!(
                "window.__messdeskLang = {}; window.__messdeskPin = {};",
                serde_json::json!(lang),
                inner(app).secret.as_ref().is_some_and(|secret| secret.pin),
            ))
            .inner_size(380.0, 440.0)
            .resizable(false)
            .maximizable(false)
            .center()
            .focused(focus);
        #[cfg(windows)]
        let builder = builder.additional_browser_args(&webview::browser_args());
        let built = builder.build();
        BUILDING.store(false, Ordering::Release);
        match built {
            Ok(window) => icon::apply_to(&window),
            Err(err) => eprintln!("could not open the lock window: {err}"),
        }
    }
}

/// Opens up after the right password: the chats come back as they were.
fn open_up<R: Runtime>(app: &AppHandle<R>) {
    let hidden = {
        let mut inner = inner(app);
        inner.locked = false;
        inner.last_activity = SystemTime::now();
        std::mem::take(&mut inner.hidden)
    };
    crate::raise_main_window(app);
    for label in hidden {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.show();
        }
    }
    if let Some(window) = app.get_webview_window(LOCK_WINDOW) {
        let _ = window.close();
    }
}

/// Checks a password against the one set, waiting longer after each wrong
/// one past the free tries. With no password set there is nothing to check.
async fn check<R: Runtime>(app: &AppHandle<R>, password: String) -> Result<(), String> {
    let lang = i18n::current(app);
    // lock.json couldn't be read at start (an antivirus or a profile not yet
    // there at login): it may be readable now.
    // Read without the lock held: the read can be slow, which is why it failed.
    let broken = inner(app).secret.as_ref().is_some_and(is_broken);
    let reread = if broken { read_secret(app) } else { None };
    let secret = {
        let mut inner = inner(app);
        if let Some(fresh) = reread.filter(|fresh| !is_broken(fresh)) {
            if inner.secret.as_ref().is_some_and(is_broken) {
                inner.secret = Some(fresh);
            }
        }
        let Some(secret) = inner.secret.clone() else { return Ok(()) };
        if inner.forgetting {
            return Err(pick(lang, "Signing out…", "Đang đăng xuất…").into());
        }
        // At most the longest wait, should the clock have been set back.
        let wait = secret.retry_at.saturating_sub(unix_now()).min(900);
        if wait > 0 {
            return Err(wait_message(lang, wait));
        }
        if inner.checking {
            return Err(pick(lang, "Checking…", "Đang kiểm tra…").into());
        }
        inner.checking = true;
        secret
    };
    let had_failures = secret.failures > 0;
    let mut next = secret.clone();
    let typed_pin = is_pin(&password);
    let right = tauri::async_runtime::spawn_blocking(move || verify(&secret, &password))
        .await
        .unwrap_or(false);
    let mut learned_pin = false;
    if right {
        next.failures = 0;
        next.retry_at = 0;
        learned_pin = learn_pin(&mut next, typed_pin);
    } else {
        next.failures += 1;
        next.retry_at = wait_after(next.failures).map_or(0, |wait| unix_now() + wait.as_secs());
    }
    // Saved before answering, so quitting doesn't skip the wait. Never over a
    // lock.json that couldn't be read: that would replace the real password
    // with none, for good.
    let saved = if is_broken(&next) || (right && !had_failures && !learned_pin) { Ok(()) } else { store(app, Some(&next)) };
    {
        let mut inner = inner(app);
        inner.checking = false;
        if inner.secret.as_ref().is_some_and(|current| current.hash == next.hash) {
            inner.secret = Some(next.clone());
        }
    }
    if right {
        return Ok(());
    }
    saved?;
    Err(match wait_after(next.failures) {
        Some(wait) => wait_message(lang, wait.as_secs()),
        None if next.pin => pick(lang, "Wrong PIN.", "Sai mã khoá.").into(),
        None => pick(lang, "Wrong password.", "Sai mật khẩu.").into(),
    })
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// 30 s after the fifth wrong password, doubling each time, at most 15 min.
fn wait_after(failures: u32) -> Option<Duration> {
    let past = failures.checked_sub(FREE_TRIES)?;
    Some(Duration::from_secs((30u64 << past.min(5)).min(900)))
}

fn wait_message(lang: Lang, secs: u64) -> String {
    match lang {
        Lang::En => format!("Too many wrong tries. Try again in {secs} s."),
        Lang::Vi => format!("Sai quá nhiều lần. Thử lại sau {secs} giây."),
    }
}

/// Stands for a lock.json that couldn't be read: no password matches it.
fn broken_secret() -> Secret {
    Secret {
        salt: String::new(),
        hash: String::new(),
        iterations: ITERATIONS,
        timeout_secs: DEFAULT_TIMEOUT_SECS,
        failures: 0,
        retry_at: 0,
        pin: false,
    }
}

fn new_secret(password: &str, timeout_secs: u64) -> Secret {
    let mut salt = [0u8; 16];
    SystemRandom::new().fill(&mut salt).expect("the system has randomness");
    let mut hash = [0u8; 32];
    pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, iterations(ITERATIONS), &salt, password.as_bytes(), &mut hash);
    Secret {
        salt: STANDARD.encode(salt),
        hash: STANDARD.encode(hash),
        iterations: ITERATIONS,
        timeout_secs,
        failures: 0,
        retry_at: 0,
        pin: is_pin(password),
    }
}

/// A password set before PINs that turns out to be 4 digits is asked in the
/// boxes from then on: known only once it has been typed right.
fn learn_pin(secret: &mut Secret, typed_pin: bool) -> bool {
    let learned = typed_pin && !secret.pin;
    secret.pin |= learned;
    learned
}

fn is_pin(password: &str) -> bool {
    password.len() == PIN_DIGITS && password.bytes().all(|b| b.is_ascii_digit())
}

fn verify(secret: &Secret, password: &str) -> bool {
    let (Ok(salt), Ok(hash)) = (STANDARD.decode(&secret.salt), STANDARD.decode(&secret.hash)) else {
        return false;
    };
    pbkdf2::verify(pbkdf2::PBKDF2_HMAC_SHA256, iterations(secret.iterations), &salt, password.as_bytes(), &hash).is_ok()
}

fn iterations(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap_or(NonZeroU32::MIN)
}

fn lock_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("lock.json"))
}

fn store<R: Runtime>(app: &AppHandle<R>, secret: Option<&Secret>) -> Result<(), String> {
    let path = lock_path(app).ok_or("no settings folder")?;
    let result = match secret {
        Some(secret) => settings::write_whole(&path, &serde_json::to_vec_pretty(secret).expect("JSON serializes")),
        None => fs::remove_file(&path).or_else(|err| if err.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(err) }),
    };
    result.map_err(|err| match i18n::current(app) {
        Lang::En => format!("Couldn't save the app lock: {err}"),
        Lang::Vi => format!("Không lưu được khoá ứng dụng: {err}"),
    })
}

// ---- The Messenger page ----

/// The page saw the user type, click, scroll or move the pointer. The worst a
/// page can do with it is keep MessDesk from locking on its own.
#[tauri::command]
pub fn report_activity<R: Runtime>(app: AppHandle<R>) {
    if !is_locked(&app) {
        touch(&app);
    }
}

// ---- The lock window ----

#[tauri::command]
pub async fn unlock<R: Runtime>(app: AppHandle<R>, password: String) -> Result<(), String> {
    check(&app, password).await?;
    open_up(&app);
    Ok(())
}

/// Forgot the password: signs out of Facebook and clears what the chats
/// stored on this computer, then takes the lock away. Getting back in takes
/// the Facebook password, as on a new computer.
#[tauri::command]
pub async fn forget_lock<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    {
        let mut inner = inner(&app);
        if !inner.locked || inner.forgetting || inner.checking {
            return Ok(());
        }
        inner.forgetting = true;
    }
    let result = sign_out_and_forget(&app).await;
    inner(&app).forgetting = false;
    if result.is_err() {
        // Still locked; the chats load again behind the lock.
        if let Some(main) = app.get_webview_window(MAIN_WINDOW) {
            let _ = main.navigate(webview::messages_url());
        }
    }
    result
}

async fn sign_out_and_forget<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let app = app.clone();
    let main = app.get_webview_window(MAIN_WINDOW).ok_or("no main window")?;
    // Ends the session on Facebook's side too, when its page has the form.
    let _ = main.eval("window.__messdeskLogOut?.()");
    tokio::time::sleep(Duration::from_secs(3)).await;
    for (label, window) in app.webview_windows() {
        if label.starts_with(POPUP_PREFIX) {
            let _ = window.close();
        }
    }
    // The signed-in page goes before the window can show: a blank one first,
    // then the browsing data, which clears in its own time. The window shows
    // only once the page is blank and Facebook's sign-in cookie is gone.
    let _ = main.navigate("about:blank".parse().expect("a valid URL"));
    main.clear_all_browsing_data().map_err(|err| err.to_string())?;
    let mut cleared = false;
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let blank = main.url().is_ok_and(|url| url.as_str() == "about:blank");
        if blank && matches!(settings::logged_in_account(&main), Ok(None)) {
            cleared = true;
            break;
        }
    }
    if !cleared {
        return Err(pick(i18n::current(&app), "Couldn't sign out. Try again.", "Chưa đăng xuất được. Hãy thử lại.").into());
    }
    store(&app, None)?;
    {
        let mut inner = inner(&app);
        inner.secret = None;
        inner.hidden.clear();
    }
    let _ = main.navigate(webview::messages_url());
    open_up(&app);
    Ok(())
}

// ---- Settings ----

#[tauri::command]
pub fn lock_status<R: Runtime>(app: AppHandle<R>) -> LockStatus {
    let inner = inner(&app);
    LockStatus {
        enabled: inner.secret.is_some(),
        pin: inner.secret.as_ref().is_some_and(|secret| secret.pin),
        timeout_secs: inner.secret.as_ref().map_or(DEFAULT_TIMEOUT_SECS, |secret| secret.timeout_secs),
    }
}

/// Sets the password, or changes it: then the current one is asked first.
#[tauri::command]
pub async fn set_lock_password<R: Runtime>(app: AppHandle<R>, current: String, password: String) -> Result<LockStatus, String> {
    if !is_pin(&password) {
        return Err(pick(i18n::current(&app), "Use 4 digits.", "Mã khoá cần đúng 4 chữ số.").into());
    }
    check(&app, current).await?;
    let timeout = inner(&app).secret.as_ref().map_or(DEFAULT_TIMEOUT_SECS, |secret| secret.timeout_secs);
    let secret = tauri::async_runtime::spawn_blocking(move || new_secret(&password, timeout))
        .await
        .map_err(|err| err.to_string())?;
    store(&app, Some(&secret))?;
    let mut inner = inner(&app);
    inner.secret = Some(secret);
    inner.last_activity = SystemTime::now();
    drop(inner);
    Ok(lock_status(app))
}

#[tauri::command]
pub async fn disable_lock<R: Runtime>(app: AppHandle<R>, current: String) -> Result<LockStatus, String> {
    check(&app, current).await?;
    store(&app, None)?;
    inner(&app).secret = None;
    Ok(lock_status(app))
}

#[tauri::command]
pub fn set_lock_timeout<R: Runtime>(app: AppHandle<R>, secs: u64) -> Result<LockStatus, String> {
    let Some(secret) = inner(&app).secret.clone() else { return Ok(lock_status(app)) };
    let next = Secret { timeout_secs: secs.min(24 * 3600), ..secret };
    store(&app, Some(&next))?;
    let mut inner = inner(&app);
    inner.secret = Some(next);
    inner.last_activity = SystemTime::now();
    drop(inner);
    Ok(lock_status(app))
}

#[tauri::command]
pub fn lock_now<R: Runtime>(app: AppHandle<R>) {
    lock(&app, How::ByHand);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_password_it_was_given() {
        let secret = new_secret("1234", 60);
        assert!(verify(&secret, "1234"));
        assert!(!verify(&secret, "12345"));
        assert!(!verify(&secret, ""));
        let other = new_secret("1234", 60);
        assert_ne!(secret.salt, other.salt, "each password gets its own salt");
        let saved: Secret = serde_json::from_slice(&serde_json::to_vec(&secret).unwrap()).unwrap();
        assert!(verify(&saved, "1234"));
        assert_eq!(saved.timeout_secs, 60);
        assert!(saved.pin, "4 digits are asked in 4 boxes");
        assert!(!new_secret("12a4", 60).pin);
        assert!(!new_secret("12345", 60).pin);
    }

    #[test]
    fn a_lock_file_it_cannot_read_opens_with_no_password() {
        assert!(!verify(&broken_secret(), ""));
        assert!(!verify(&broken_secret(), "1234"));
        let old: Secret = serde_json::from_str(r#"{"salt":"","hash":"","iterations":1,"timeoutSecs":30}"#).unwrap();
        assert_eq!((old.failures, old.retry_at, old.pin), (0, 0, false));
    }

    #[test]
    fn an_old_password_of_4_digits_becomes_a_pin() {
        let mut old: Secret = serde_json::from_str(r#"{"salt":"","hash":"","iterations":1,"timeoutSecs":30}"#).unwrap();
        assert!(!learn_pin(&mut old, false), "a longer password stays one field");
        assert!(!old.pin);
        assert!(learn_pin(&mut old, true), "saved once");
        assert!(old.pin);
        assert!(!learn_pin(&mut old, true), "already a PIN: nothing to save");
    }

    #[test]
    fn waits_longer_after_each_wrong_try() {
        assert_eq!(wait_after(4), None);
        assert_eq!(wait_after(5), Some(Duration::from_secs(30)));
        assert_eq!(wait_after(6), Some(Duration::from_secs(60)));
        assert_eq!(wait_after(9), Some(Duration::from_secs(480)));
        assert_eq!(wait_after(10), Some(Duration::from_secs(900)));
        assert_eq!(wait_after(40), Some(Duration::from_secs(900)));
    }
}
