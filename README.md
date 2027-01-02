<div align="center">

<img src="assets/icon/drift-1024.png" width="128" alt="drift icon">

# drift

**A free and open source, ultra-lightweight desktop client for Microsoft Teams chats and
channels, written in Rust.**

[![CI](https://img.shields.io/github/actions/workflow/status/domknez/drift/ci.yml?branch=main&label=CI&style=flat-square&labelColor=0e0e11)](https://github.com/domknez/drift/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-7367cc?style=flat-square&labelColor=0e0e11)](LICENSE)
![Free and open source](https://img.shields.io/badge/free%20%26%20open%20source-yes-7367cc?style=flat-square&labelColor=0e0e11)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-7367cc?style=flat-square&labelColor=0e0e11)
[![Ko-fi](https://img.shields.io/badge/support-Ko--fi-7367cc?style=flat-square&labelColor=0e0e11)](https://ko-fi.com/domknez)

[Features](#features) · [Install](#install) · [Build](#build) · [Guide][guide] · [Releases](https://github.com/domknez/drift/releases/latest)

<p>
<picture>
  <source media="(prefers-color-scheme: light)" srcset="assets/screenshots/chats-light.png">
  <img src="assets/screenshots/chats-dark.png" width="100%" alt="drift with a made-up workspace: the list of chats and channels, a channel with a code block and a bot's card, and a thread open beside it">
</picture>
</p>

</div>

drift is for the way most people actually use Teams: messages with colleagues, a few
channels to keep an eye on, and the odd call. It shows just that, in one calm sidebar.

drift is free software: free to use, study, modify and share under the [MIT license](LICENSE).
No ads, no telemetry, no account with us: sign in with your own Microsoft account, work,
school or personal.

A single native process and a binary measured in megabytes: no browser engine, no helper
processes, no idle CPU, and a fraction of the memory the official app keeps busy doing
nothing. The window only redraws when something on it changes.

> [!NOTE]
> **Early days.** Messages, live updates and notifications all work across your chats,
> channels and teams. Calls still open in Teams itself.

## Features

<table>
<tr>
<td width="50%" valign="top">

**[Chats and channels][chats]**<br>
Bubbles, threads beside the channel, reactions, pictures, link previews and code in colour

</td>
<td width="50%" valign="top">

**[Writing][writing]**<br>
Markdown or a formatting bar, mentions, Teams' emoji and your organisation's own, drafts kept

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Search][search]**<br>
Names and messages across every chat and channel, and find in a conversation

</td>
<td width="50%" valign="top">

**[Notifications][notifications]**<br>
Per chat and channel, keywords, quiet hours, and a pause from the menu

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Calendar and meetings][calendar]**<br>
The next two weeks of meetings, the one on now in the top bar with *Join*

</td>
<td width="50%" valign="top">

**[People and status][people]**<br>
Status, a status message and out of office, yours and everyone's, and profiles

</td>
</tr>
<tr>
<td width="50%" valign="top">

**[Saved and reminders][saved]**<br>
Messages saved for later, and reminders of them at a time you pick

</td>
<td width="50%" valign="top">

**[Light on the machine][light]**<br>
One native process, no browser engine, updates itself

</td>
</tr>
</table>

[The guide][guide] describes them all, with [signing in][signing-in], [settings][settings],
[privacy][privacy] and [shortcuts][shortcuts].

[guide]: docs/guide.md
[signing-in]: docs/guide.md#signing-in
[chats]: docs/guide.md#chats-and-channels
[writing]: docs/guide.md#writing
[search]: docs/guide.md#search
[notifications]: docs/guide.md#notifications
[calendar]: docs/guide.md#calendar-and-meetings
[people]: docs/guide.md#people-and-status
[saved]: docs/guide.md#saved-and-reminders
[light]: docs/guide.md#light-on-the-machine
[settings]: docs/guide.md#settings
[privacy]: docs/guide.md#privacy
[shortcuts]: docs/guide.md#shortcuts

## Install

Download the latest version for your platform from
[Releases](https://github.com/domknez/drift/releases/latest): zips for macOS (Apple
Silicon, Intel, or both in one app) and Windows 10/11, and a tarball for Linux x86_64.
You need a Microsoft account: work or school for everything, personal for chats.

<details>
<summary><b>macOS</b>: allow the first launch</summary>

Unzip `drift-…-macos-universal.zip` (or the smaller `-macos-arm64` for Apple silicon,
`-macos-x86_64` for Intel) and drag `drift.app` to Applications. Releases aren't
notarized by Apple yet, so the first launch is blocked: open it with right-click → Open,
or run `xattr -dr com.apple.quarantine /Applications/drift.app` once.

</details>

<details>
<summary><b>Windows</b>: if SmartScreen shows a warning</summary>

Unzip `drift-…-windows-x86_64.zip` and run `drift.exe`. On a SmartScreen warning choose
**More info → Run anyway**.

</details>

<details>
<summary><b>Linux</b>: what it needs</summary>

Unpack `drift-…-linux-x86_64.tar.gz` and run `./drift`. It needs glibc 2.35 or newer
(Ubuntu 22.04, Debian 12 and later), GTK 3, WebKitGTK 4.1 and D-Bus.

</details>

### Updates

Later versions install themselves. drift looks for one now and then, downloads it in the
background (checked against the release's SHA-256 sums) and offers *Restart to update* in
the top bar. Quitting installs it too. Turn it off under your picture (*Update
automatically*), or update from a terminal with `drift update`.

## Build

Linux needs D-Bus, GTK 3 and WebKitGTK 4.1 development packages (see
`.github/linux-deps.sh`). Then, on every system:

```sh
cargo build --release
./target/release/drift
```

On macOS, `scripts/bundle-macos.sh` makes `dist/drift.app`, with its icon and an identity
of its own, which notifications need. Drag it to Applications.

### Releases

- **Merging a pull request into `main` releases it.** `.github/workflows/tag.yml` tags it
  with the next patch version (`v0.1.0` → `v0.1.1`) and `release.yml` builds and
  publishes it for all three platforms. PR labels: `release: minor` (`v0.2.0`),
  `release: major` (`v1.0.0`), or `release: none` to merge without releasing.
- **Commits pushed straight to `main` are released by hand:** *Actions → Tag → Run
  workflow*, choosing patch, minor or major.
- **A version tag pushed by hand** starts its own release, and the next versions count
  on from it: `git tag -a v0.2.0 -m "drift 0.2.0" <commit> && git push origin v0.2.0`.

Adding the Apple secrets listed in `.github/workflows/release.yml` makes the release sign
the macOS app with a Developer ID and notarize it. Without them it's signed ad hoc.

## Troubleshooting

`DRIFT_LOG=debug` (or `info`, `trace`) prints diagnostics to the terminal. The log file
is in Settings → Help (*Show log file*).

These check the Teams side without opening the window, with the stored sign-in (sign in
with the app first). None print names or message text:

```sh
drift status         # who you show as, your status message and out of office
drift notifications  # what the system allows drift's notifications
drift listen         # what kind of change each push from Teams is
drift shape          # the structure of what the services answer
```

`DRIFT_DEMO=1` opens a made-up workspace instead of your account (with
`DRIFT_THEME=light|dark`), and `DRIFT_SCREENSHOT=file.png` saves the window once it has
loaded and quits. The screenshots here are made that way.

## Project structure

<details>
<summary>What's in <code>src/</code></summary>

```
src/
├── main.rs        entry point: the app, the sign-in window (login.rs), or a command
├── backend.rs     the Backend trait the UI talks to, and its errors
├── model/         conversations, teams, channels, messages; message HTML as styled
│                  runs (text.rs), Markdown typed as Teams' HTML (markdown.rs), code in
│                  colour (highlight.rs), link previews, emoji, times
├── teams/         Microsoft Teams: signing in and tokens (auth.rs), requests (http.rs),
│                  answers as model types (parse.rs), pushed changes (trouter.rs)
├── ui/
│   ├── app.rs        the sign-in page or the workspace, the theme
│   ├── workspace.rs  the signed-in state: sidebar, open conversation, refreshes
│   ├── views/        the top bar, the list, the conversation, the thread, Settings,
│   │                 profiles, sheets, sign-in
│   ├── widgets.rs    avatars, message text, cards, reactions
│   └── style/        palette, type scale, metrics, icons: all visual constants
├── notify.rs      the system's notifications and the Dock's unread count
├── reminders.rs   "Remind me", kept next to the settings
├── saved.rs       saved messages, kept next to the settings
├── browser.rs     where links open
├── demo.rs        a made-up workspace (DRIFT_DEMO=1) for screenshots
├── login.rs       "Sign in with Microsoft" webview helper (its own process)
├── credentials.rs the sign-in in one OS keychain item
├── settings.rs    settings file
├── update.rs      new versions from GitHub releases: check, download, install
└── log.rs         DRIFT_LOG levels and the log file
```

</details>

- **The same services as Teams on the web.** The chat service for conversations and
  messages, the chat aggregator for teams, channels and chats, the middle tier for
  people's names, and Microsoft Graph for out of office. drift signs in with the Teams
  web client's public client id, so no app registration and no administrator are
  needed.
- `cargo test` covers the parsers (message HTML, the services' answers, times), Markdown,
  settings and the sign-in helpers.

## Support

drift is free and stays free, with no ads and no tracking. If it makes your workday
calmer, you can buy me a coffee on [Ko-fi](https://ko-fi.com/domknez): it buys time for
new features and fixes. Never expected, always appreciated.

## Maintainer and contributors

<div align="center">

<a href="https://github.com/domknez"><img src="https://images.weserv.nl/?url=avatars.githubusercontent.com/domknez&w=192&h=192&fit=cover&mask=circle&output=png" width="96" alt="Domagoj Knez" title="Domagoj Knez"></a><br>
[![Maintainer: Domagoj Knez](https://img.shields.io/badge/maintainer-Domagoj%20Knez-7367cc?style=flat-square&labelColor=0e0e11)](https://github.com/domknez)

<p>
<a href="https://github.com/domknez/drift/graphs/contributors"><img src="https://img.shields.io/badge/contributors-see%20all-7367cc?style=flat-square&labelColor=0e0e11" alt="Contributors: see all"></a>
</p>

</div>

## Credits

- Typefaces, all under the SIL Open Font License (`assets/fonts/OFL-*.txt`): Geist and
  Geist Mono, Inter and Noto Emoji.
- Built with [egui](https://github.com/emilk/egui), [ureq](https://github.com/algesten/ureq),
  [tungstenite](https://github.com/snapview/tungstenite-rs) and
  [wry](https://github.com/tauri-apps/wry).
- Screenshots use a made-up demo workspace: the people, teams and messages in them are
  invented.

## License

drift is free and open source software, released under the [MIT license](LICENSE).
Contributions are welcome.

## Disclaimer

> [!NOTE]
> drift is an unofficial client and is not affiliated with or endorsed by Microsoft.
> Microsoft Teams is a trademark of Microsoft Corporation. drift uses the same services
> the Teams web app does, which are not a documented public API: they may change at any
> time, and your organisation's policies apply to drift as they do to any Teams client.
