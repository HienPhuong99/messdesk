<p align="center">
  <img src="site/assets/icon-256.png" width="128" alt="MessDesk">
</p>

<h1 align="center">MessDesk</h1>

<p align="center">
  <b>Messenger, back on your desktop.</b><br>
  A small, native app for your chats on macOS, Windows and Linux.
</p>

<p align="center">
  <a href="https://github.com/HienPhuong99/messdesk/releases/latest">Download</a> ·
  <a href="README.vi.md">Tiếng Việt</a>
</p>

<p align="center">
  <a href="https://github.com/HienPhuong99/messdesk/releases/latest"><img src="https://img.shields.io/github/v/release/HienPhuong99/messdesk?label=release" alt="Latest release"></a>
  <a href="https://github.com/HienPhuong99/messdesk/actions/workflows/ci.yml"><img src="https://github.com/HienPhuong99/messdesk/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/HienPhuong99/messdesk" alt="MIT license"></a>
</p>

<p align="center"><img src="site/assets/og.png" width="720" alt="MessDesk"></p>

Meta shut down the Messenger desktop apps in December 2025 and messenger.com in
April 2026; chats on the web now live at facebook.com/messages. MessDesk gives them
a window of their own again and makes it feel like the old app.

## This fork: MessDesk

**MessDesk** ([HienPhuong99/messdesk](https://github.com/HienPhuong99/messdesk)) is a fork of
[toanbku/fmess](https://github.com/toanbku/fmess) by Toan Ho, tuned for Windows and a
Zalo PC look. Vietnamese user guide: [HUONG-DAN.md](HUONG-DAN.md). What it changes:

- Its own name and app ID (`MessDesk`, `io.github.hienphuong99.messdesk`), so it installs
  next to the original fMess without sharing its install folder, settings, login,
  notifications or Open at Login entry.
- Updates come from [this fork's releases](https://github.com/HienPhuong99/messdesk/releases/latest),
  signed with this fork's own key; it never installs the original's updates.
- Starts with the Zalo theme and spell check off. The Zalo rail's buttons all work:
  Messages, Contacts (new message), My Cloud (your chat with yourself), Settings.
- Right-click a photo › Copy Image. `Ctrl+/` lists every shortcut. `Ctrl+Alt+M`
  shows or hides the app from anywhere (Settings › General).
- Windows: the taskbar badge shows the number of unread chats (1-9, then 9+), the
  tray icon's tooltip says it too, and the taskbar button flashes when a message
  notification comes in while the app isn't in front. Open at Login follows Task
  Manager › Startup.
- Windows: Messenger loads once at startup, and a window hidden in the tray keeps
  its timers running, so notifications aren't held back.

To release it, the repository owner adds the secret `TAURI_SIGNING_PRIVATE_KEY`
(the contents of the private key `.signing/messdesk.key`, in a folder git ignores;
it has no password, so `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` stays unset) under
**Settings → Secrets and variables → Actions** on GitHub, then follows
[Releasing](#releasing). Never commit that key.

## Features

- **Real notifications.** Sender photos, group names and quick reply right in
  the banner (macOS). Reading a chat clears its notifications.
- **Voice and video calls**, end-to-end encrypted chats included on macOS.
- **Just your chats.** No feed, no reels, no top bar; the window buttons float
  over the page like the old app.
- **Block Typing.** Nobody sees "typing…" while you draft.
- **App lock.** A password, asked when MessDesk starts and after it sits
  unused (30 seconds to an hour), like a phone's lock screen. Notifications say
  only "New message" while it's locked, and those already shown leave Action
  Center / Notification Center as it locks (by hand, on its own, or both: your
  choice in Settings).
- **Messenger's settings in one place.** Sounds, Do Not Disturb, dark mode and
  active status next to MessDesk's own, synced with your phone.
- **Themes.** Messenger's own look, or Zalo, WhatsApp and Teams looks, each in light
  and dark. Add your own from a CSS file.
- **Keyboard first.** Shortcuts below; opening a chat puts the cursor in its message box.
- **Zoomable photos.** Pinch or double-click in the photo viewer.
- **Always there.** Unread badge on the Dock or taskbar, a tray icon, keeps running
  when the window is closed.
- **Clean links.** Links in chats open in your browser without Facebook's
  redirect and tracking tags.
- **Updates itself.** MessDesk checks GitHub for new versions and installs them
  when you say so.
- **Small.** A few MB, because it uses the system webview instead of bundling Chromium.

## Install

Download the build for your system from the
[latest release](https://github.com/HienPhuong99/messdesk/releases/latest).

| System | Download |
|---|---|
| macOS 12+, Apple silicon (M1 and later) | [MessDesk-mac-apple-silicon.dmg](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-mac-apple-silicon.dmg) |
| macOS 12+, Intel | [MessDesk-mac-intel.dmg](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-mac-intel.dmg) |
| Windows 10 and 11 | [MessDesk-windows-setup.exe](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-windows-setup.exe) · portable, no installing: [MessDesk-windows-portable.exe](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-windows-portable.exe) |
| Linux | [AppImage](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.AppImage) · [.deb](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.deb) · [.rpm](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.rpm) · ARM64: [AppImage](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.AppImage) · [.deb](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.deb) · [.rpm](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.rpm) |

The Mac app isn't signed or notarized by Apple: if macOS won't open it, go to System Settings › Privacy & Security and click **Open Anyway**.

The portable app is a single .exe for computers that don't allow installing software: put it anywhere and open it. Your chats and settings stay in your user folder, as with the installed app. When there is a new version, MessDesk opens its download; use the new file in place of the old one.

If Windows says it protected your PC, click **More info**, then **Run anyway**:
MessDesk isn't code-signed for Windows yet, so SmartScreen doesn't know it.

If MessDesk says it can't find the WebView2 Runtime, install it from [Microsoft's WebView2 page](https://developer.microsoft.com/microsoft-edge/webview2) (Evergreen): Windows 10 and 11 include it, but some trimmed-down builds remove it.

## Keyboard shortcuts

On Windows and Linux, use Ctrl instead of ⌘.

| Shortcut | Action |
|---|---|
| `⌘K` | Search chats |
| `⌘N` | New message |
| `⌘1` … `⌘9` | Open the 1st … 9th chat |
| `⌘⇧]` / `⌘⇧[`, `⌃Tab` / `⌃⇧Tab` | Next / previous chat |
| `⌘⇧H` | Back to the chat list |
| `⌘+` / `⌘−` / `⌘0` | Zoom in / out / actual size |
| `⌘,` | Settings |
| `⌘L` | Lock MessDesk (asks for the App Lock password) |
| `⌘/` | Show all shortcuts |
| `⌘⌥M` (anywhere) | Show or hide MessDesk (Settings › General) |

## Compared with other apps

Checked on November 1, 2026: each project's GitHub page, its latest Mac download (Apple silicon) and macOS's own signature check. The MessDesk column is from its December 7, 2026 release (0.1.41).

| | MessDesk | [Messenger Next](https://github.com/rozsazoltan/messenger) | [Caprine](https://github.com/sindresorhus/caprine) | [Ferdium](https://github.com/ferdium/ferdium-app) | A browser tab |
|---|---|---|---|---|---|
| Made for | Messenger | Messenger | Messenger | Many services in one app | All of Facebook, feed included |
| Source code | Open (MIT) | Closed | Open (MIT) | Open (Apache 2.0) | – |
| Mac download | 5.9 MB | 9.6 MB | 98 MB | 160 MB | – |
| Built on | System webview (Tauri) | System webview (Tauri) | Electron | Electron | Your browser |
| Mac app signed | No | No | Yes | Yes, notarized | – |
| Latest release | December 2026 | September 2026 | January 2026, before messenger.com closed | September 2026 | – |

Why the source matters: a Messenger app holds your Facebook login and sees every message. MessDesk's code is public, so anyone can check what it does with them and build it themselves; a closed-source app has to be taken on its developer's word.

## Privacy

MessDesk shows facebook.com/messages in your system's own webview. You sign in on
Facebook's page; MessDesk never sees your password, has no server and sends no
analytics. The page can ask MessDesk for only a handful of things, like showing a
notification (`src-tauri/capabilities/messenger-web.json`); it can't read your
files or run programs.

## Make a theme

A theme is one CSS file: add it in **Settings › Theme › Add…**. Start from
[`themes/starter/starter.css`](themes/starter/starter.css) for your own colours, or let a
coding agent copy another app's look with the skill in
[`.claude/skills/messdesk-theme`](.claude/skills/messdesk-theme/SKILL.md): screenshots of that app
are enough. [`themes/README.md`](themes/README.md) has the details and how to send a theme
in for everyone.

## Build from source

You need Rust (stable), Node.js and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run tauri dev       # run with live logs
npm run tauri build     # .app/.dmg, .msi/.exe, .deb/.rpm/.AppImage
```

Run the tests with `cargo test` in `src-tauri/`.

Sender photos and quick reply in macOS notifications need a signed build with
the Communication Notifications entitlement: put the provisioning profile in
`src-tauri/signing/` and build with `--config src-tauri/tauri.signed.conf.json`.
Other builds show plain notifications.

## Releasing

1. Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`.
2. Push a tag such as `v0.2.0`. The [Release workflow](.github/workflows/release.yml)
   builds every platform into a draft release, with signed update archives and `latest.json`.
3. Publish the draft. Installed copies offer the update within a few hours, or
   right away from **Check for Updates…**.

The website in `site/` is deployed to hienphuong99.github.io/messdesk by
[GitHub Pages](.github/workflows/pages.yml) on every push to `main`, once Pages is turned on
in the repository's Settings › Pages (Source: GitHub Actions).

## How it works

The window loads facebook.com/messages directly. MessDesk adds one script to the
page (`src-tauri/src/inject/`, joined into one script at build time) that restyles it through Facebook's own CSS
variables, adds the shortcuts and settings, and hands notifications to the
operating system. Calls in encrypted chats use Facebook's own WebKit path,
which Facebook keeps behind a flag; MessDesk turns it on (Settings → Calls).

## Known limitations

- Facebook changes its web app often; an update on their side can break something
  until MessDesk catches up.
- On Linux, calls depend on WebKitGTK's WebRTC support.
- On Windows and Linux, the webview may throttle a hidden window.

## Credits

MessDesk by [HienPhuong99](https://github.com/HienPhuong99), based on
[fMess](https://github.com/toanbku/fmess), made with ♥ by [Toan Ho](https://github.com/toanbku).

MessDesk is not affiliated with, endorsed by or sponsored by Meta Platforms, Inc.
Messenger and Facebook are trademarks of Meta Platforms, Inc.

## License

[MIT](LICENSE)
