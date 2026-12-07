<div align="center">
  <img src="native-icon.png" alt="Native Furcadia icon" width="96" />
  <h1>Native Furcadia</h1>
  <p><strong>A fast, standalone native desktop client for exploring Furcadia dreams, trading, roleplaying, and keeping up with the people you know — on Linux, Windows, and macOS, with no Wine required.</strong></p>
  <p>
    <img src="https://img.shields.io/github/v/release/morganlowe/native-furcadia?label=Version&style=flat-square" alt="Latest release" />
    <img src="https://img.shields.io/badge/License-CC%20BY--NC--SA%204.0-blue?style=flat-square" alt="CC BY-NC-SA 4.0 license" />
    <img src="https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey?style=flat-square" alt="Linux, Windows, and macOS" />
    <img src="https://img.shields.io/badge/Stack-Rust%20%7C%20egui-orange?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust and egui" />
  </p>
  <p>
    <a href="https://github.com/morganlowe/native-furcadia/wiki">Wiki</a>
    ·
    <a href="https://github.com/morganlowe/native-furcadia/releases">Releases</a>
    ·
    <a href="https://github.com/morganlowe/native-furcadia/issues">Report a Bug</a>
    ·
    <a href="https://github.com/morganlowe/native-furcadia/issues">Request a Feature</a>
    ·
    <a href="https://github.com/morganlowe/native-furcadia/security">Security</a>
  </p>
</div>

---

![Native Furcadia with fictional demo characters, Furcadia-formatted emotes and chat, whisper tabs, Pounce, and Saved Dreams](mockups/demo-chat-screenshot-reference-v3.png)

<details>
<summary><strong>Screenshots: Settings &amp; Customization (Skins, Fonts, Colors, Alerts, Cloud Sync &amp; Cache)</strong></summary>

<br />

#### Dream Window Skins, Fonts, Portrait Sizing & Full Color Customization
![Settings — Skins, fonts, portrait sizing, and live-preview chat/tab/window color pickers](mockups/settings-appearance-colors.png)

#### Animations, Whispers, Dice, Audio, Mentions & Window/Tray Behavior
![Settings — Animations, whisper and dice behavior, audio, mention alerts, taskbar flash, and system tray options](mockups/settings-behavior-alerts.png)

#### Chat & Whisper Logs, Cloud Folder Sync, Cached Downloads & Windows Importer
![Settings — Shared/per-character log retention, Nextcloud/Drive/Dropbox folder sync, avatar/dream cache manager, and Windows Furcadia importer](mockups/settings-logs-sync-cache.png)

</details>

Native Furcadia is an independent, natively compiled Rust client for Furcadia built with `egui`. It runs **standalone out of the box** on clean Linux, Windows, and macOS installs — automatically fetching stock modern and legacy game patches, species, dynamic Digo avatars, portraits, and dreams without requiring Wine or a pre-existing installation — while still letting you import your existing Windows or Wine Furcadia files whenever you want.

Alongside the graphical desktop client (`furc-gui`), the repository provides a script-friendly command-line client (`furc-cli`) and a reusable Rust library (`furcadia_client`) for Furcadia networking, protocol handling, and archive decoding.

## Why Native Furcadia?

- **True native performance & long-session stability**: compiled to a small native Rust executable for Linux, Windows, and macOS with zero Wine, compatibility layers, or browser bloat — with bounded GPU/sprite caches, capped in-memory chat history, clean tab teardown, and hardened archive/decompression limits for overnight sessions.
- **Ready on a fresh install**: connects cleanly on first launch and downloads public modern/legacy stock patches, species, dynamic avatars, portraits, and dream assets automatically.
- **Multi-alt power in one window**: keep multiple logged-in characters open simultaneously as reorderable character tabs, complete with per-character cookie counts preserved across tab switches and an accidental-close confirmation prompt when closing with multiple characters open.
- **Built for daily RP and trading**: includes dedicated **Cookie**, **Gift**, and **Trade** menus right on the player card, inline Furcadia smiley sprites, `[bracketed text]` highlighting, rich text buttons, and a configurable dice roller.
- **Clean, distraction-free UI**: crisp plain-text and ASCII interface free of emoji clutter, with customizable themes, fonts, sizes, and colors.
- **Keep everything yours**: optionally import existing maps, portraits, settings, Pounce watchlists, and logs, or sync preferences and logs across computers through your own cloud-synced folder.

## Features

<details>
<summary><strong>Playing, Dreams, and Avatars</strong></summary>

- Sign in with an account email or individual character credentials, with multi-character support in a single window.
- Render Furcadia dreams natively (`Fox5`, `FSHX`, `FSH`, and `FR01` archives; map formats `V01.40` and `V01.50`) with Furcadia palette/color remapping, animated avatars, dynamic Digo avatars, remappable/custom portraits, and player badges.
- Switch between 1x default Furcadia view range or zoomed exploration, and choose from Dream Window themes (`ClassicPurple`, `DragonHoard`, `KitterMagic`, `FerianWylde`).
- Navigate via main map shortcuts, `furc://` Dream URLs, **Saved Dreams** bookmarks, and sidebar Digo controls for wings, toggles, costumes, and Digo abilities.
- Built-in sound effects and dream music toggles.

</details>

<details>
<summary><strong>Player Card, Secure Trading, Cookies, and Gifts</strong></summary>

- Look at any player to open their portrait card with one-click **Whisper**, **Join**, **Summon**, **Follow**, and **+Pounce / -Pounce** controls.
- **Cookie menu**: run `Make Cookie`, `Give Cookie`, `Make Secret Cookie`, and `Give Secret Cookie` straight from a player's card, with per-character active and bank cookie counts preserved across alt tabs (no more stray `info` output on tab switches).
- **Gift menu**: quickly send `Give Item`, roses, bouquets, bracelets, snugs, and other items directly to the looked-at player.
- **Trade menu**: initiate and complete secure trades cleanly from the other-character card (`Start Trade`, `Trade Status`, `Add Common Item` dropdown for portraits/wings/gifts/DragonScales, inline `Item` `+Add` / `-Rem` for any custom item or currency like `GD 50`, inline `Reason` `Set`, `Accept Trade`, `Reject Trade`, and `End Trade`).
- Proper Furcadia speech-prefix (`"`) wire routing for `trade-*`, `gift-*`, `give-*`, `discard-*`, and cookie commands whether entered in Main Chat, Whisper tabs, detached whisper windows, `/cmd`, `` `cmd ``, or player menus — without breaking ordinary whisper messages like `"give me a minute"`.

</details>

<details>
<summary><strong>Chat, Whispers, and Roleplay Tools</strong></summary>

- Character-colored names and clean channel formatting across Main Chat and whispers.
- `[bracketed text]` automatically highlighted in blue inside chat and whisper messages for easy OOC / RP tag scanning.
- Inline Furcadia smiley sprites rendered in chat, player lists, Pounce rows, and the smiley picker.
- Unread **yellow** and active **light-blue** tab highlights across both character tabs and whisper tabs so missed messages stand out immediately.
- Drag-to-reorder character and whisper tabs, plus pop-out / dockable windows for whispers and Pounce.
- Bold/Italic/Underline formatting buttons, a clickable link builder (`https://` and `furc://`), configurable dice roller (`1d20`, `1d100`, etc.), built-in spell checker/autocorrect, and `F1` hotkeys.

</details>

<details>
<summary><strong>Pounce, Notifications, and System Tray</strong></summary>

- Real-time Pounce friend watchlist with online/offline status indicators and Pounce list import.
- Saved Dreams list alongside Pounce so favorite maps stay one click away.
- Configurable notifications for Pounce alerts, whispers, and mentions, plus taskbar flashing, Linux system tray alert blinking / unread badge, and in-client Furcadia news.

</details>

<details>
<summary><strong>Logging and Cloud Folder Sync</strong></summary>

- Local chat and whisper logging with a searchable in-client log viewer and configurable retention.
- Logs default to a single **Furcadia-style shared folder** across all characters, with an optional **per-character folder** mode in Settings.
- Sync preferences and logs between computers via any folder-sync tool you already use — **Nextcloud**, **Google Drive for desktop**, **Dropbox**, or similar — without special account linking inside the client.

</details>

<details>
<summary><strong>Interface, Settings, and Cache Tools</strong></summary>

- Dedicated Settings tab with full **Colors** customization (live preview, opaque RGB pickers, cloud-synced color profiles, and one-click resets covering regular chat, `[bracket text]`, your speech, emotes, whispers/trade, emits/links, shouts, dice rolls, system/warnings/errors, typed input, active/unread/inactive tabs, and custom window/panel/accent colors), plus font/portrait sizing, themes, audio, notifications, spell check, and Windows asset import.
- **Cached Downloads** manager in Settings to inspect avatar and dream cache disk usage and flush or re-download cached avatars, dreams, or all downloads with one click if downloaded files ever need a fresh copy.
- Clean emoji-free text/ASCII UI controls across every menu, tab, and toolbar, plus automatic update checks when a newer GitHub release is published.

</details>

## Bring your Furcadia files with you

Importing is completely optional: the client works standalone on a fresh install and fetches public game assets on demand. If you already play Furcadia on Windows or Wine, the built-in importer can bring over maps, patches, portraits, settings, character details, Pounce lists, and logs from common install and Documents paths — or any folder you pick manually.

To sync settings and logs across multiple computers with Nextcloud, Google Drive for desktop, or Dropbox:

1. Create or choose a dedicated folder inside your provider's locally synced directory (for example, `Nextcloud/Native Furcadia Sync/`).
2. In Native Furcadia, open **Settings -> Logs**, select that folder, and click **Use Folder**.
3. Choose the same synced folder on each computer. When switching machines, let your sync provider finish syncing before launching, and restart the client after connecting if needed so it picks up the newest shared preferences.

The client manages per-machine preferences as `settings-<device>.ini` at the top level and stores logs under `logs/<device>/`, combining per-device logs automatically in the log viewer. Account email, passwords, and auto-login credentials remain only in each computer's local app configuration.

The client reads `Fox5`, `FSHX`, `FSH`, and `FR01` asset archives and supports Furcadia map formats `V01.40` and `V01.50`. Proprietary game files are not bundled in this repository; public assets are fetched from Furcadia's public servers or read from your own local installation.

## Three ways to use it

- **GUI (`furc-gui`)** — the full desktop client with dream rendering, multi-alt character tabs, whisper tabs, Trade/Gift/Cookie player card menus, Pounce, log viewer, importer, and cache management.
- **CLI (`furc-cli`)** — a terminal client for connecting, chatting, sending raw protocol commands, and watching Pounce friends from a shell or script.
- **Rust library (`furcadia_client`)** — reusable crate covering Furcadia networking, protocol parsing/encoding, authentication, map and FOX5/FSH archive decoding, palette remapping, and world state.

## Documentation (Wiki)

Full guides and references live on the [Native Furcadia Wiki](https://github.com/morganlowe/native-furcadia/wiki):

- [Wiki Home](https://github.com/morganlowe/native-furcadia/wiki)
- [Installation](https://github.com/morganlowe/native-furcadia/wiki/Installation) — prebuilt packages, Flatpak, and building from source
- [Getting Started](https://github.com/morganlowe/native-furcadia/wiki/Getting-Started) — first-run asset downloader, Character Select, and multi-alt tabs
- [User Guide](https://github.com/morganlowe/native-furcadia/wiki/User-Guide) — dream window, chat & whispers, Cookies/Gifts/Trade, Pounce, and tray
- [Keyboard Shortcuts & Commands](https://github.com/morganlowe/native-furcadia/wiki/Keyboard-Shortcuts-and-Commands) — hotkeys and chat/wire command routing
- [Settings & Customization](https://github.com/morganlowe/native-furcadia/wiki/Settings-and-Customization) — skins, fonts, RGB colors, alerts, cache tools, and file paths
- [Importing & Cloud Sync](https://github.com/morganlowe/native-furcadia/wiki/Importing-and-Cloud-Sync) — Windows/Wine importer, shared logs, and Nextcloud/Drive/Dropbox sync
- [Command-Line Client](https://github.com/morganlowe/native-furcadia/wiki/Command-Line-Client) — `furc-cli` flags and slash commands
- [Troubleshooting & FAQ](https://github.com/morganlowe/native-furcadia/wiki/Troubleshooting-and-FAQ) — TLS notice, portrait/cache refreshes, macOS Gatekeeper, and Linux tray
- [Developer & Architecture Guide](https://github.com/morganlowe/native-furcadia/wiki/Developer-and-Architecture-Guide) — crate modules, formats, security bounds, tests, and packaging
- [Android Port Roadmap](https://github.com/morganlowe/native-furcadia/wiki/Android-Port-Roadmap) — early experimental status and future plans

## Get the client

Prebuilt packages are published on the [GitHub Releases page](https://github.com/morganlowe/native-furcadia/releases). Choose the asset for your operating system:

| Platform | Release asset |
| --- | --- |
| Arch Linux, CachyOS, Manjaro, EndeavourOS | `furcadia-native-<version>-1-x86_64.pkg.tar.zst` |
| Debian, Ubuntu, Linux Mint | `furcadia-native_<version>_amd64.deb` |
| Fedora, RHEL, Rocky, AlmaLinux, openSUSE | `furcadia-native-<version>-1.<dist>.x86_64.rpm` |
| Windows 64-bit | `FurcadiaNative-Setup-<version>-x86_64.exe` |
| macOS (Apple Silicon) | `FurcadiaNative-<version>-macos-arm64.dmg` |

On Arch Linux, CachyOS, Manjaro, and EndeavourOS, install the downloaded package with:

```sh
sudo pacman -U ./furcadia-native-<version>-1-x86_64.pkg.tar.zst
```

On Debian-based distributions, install the downloaded package with:

```sh
sudo apt install ./furcadia-native_<version>_amd64.deb
```

On RPM-based distributions, install the downloaded package with:

```sh
# Fedora / RHEL / Rocky / AlmaLinux
sudo dnf install ./furcadia-native-<version>-1*.x86_64.rpm

# openSUSE
sudo zypper install --allow-unsigned-rpm ./furcadia-native-<version>-1*.x86_64.rpm
```

The Windows installer installs both `furc-gui` and `furc-cli`, creates a Start Menu shortcut, and registers an uninstaller in Windows Apps & Features.

On macOS, open the `.dmg` and drag **Furcadia Native Client** to **Applications** (`furc-cli` is also bundled inside `Contents/MacOS/`). Because the app is ad-hoc signed without an Apple Developer notarization certificate, clear the quarantine attribute before first launch if Gatekeeper blocks it:

```sh
xattr -dr com.apple.quarantine "/Applications/Furcadia Native Client.app"
```

## Build from source & build packages

You will need the [stable Rust toolchain](https://www.rust-lang.org/tools/install). Linux builds also need the system development libraries required by `eframe`/`winit` and OpenSSL (`libx11`, `libxcb`, `libxkbcommon`, OpenGL, and `openssl`/`pkg-config` dev packages).

```sh
git clone https://github.com/morganlowe/native-furcadia.git
cd native-furcadia
cargo build --release --locked --bins
```

The compiled binaries are written to `target/release/furc-gui` and `target/release/furc-cli`. Launch the graphical client with `./target/release/furc-gui`.

To build native installer packages from source:

- **Arch Linux (`makepkg`)**:
  ```sh
  sudo pacman -S --needed base-devel rust git libx11 libxcb libxkbcommon libglvnd curl bzip2 unzip openssl pkgconf
  cd packaging/arch && makepkg -si
  ```
- **Debian / Ubuntu / Linux Mint (`.deb`)**:
  ```sh
  sudo apt-get install -y build-essential dpkg-dev pkg-config libssl-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev curl bzip2 unzip
  ./packaging/debian/build-deb.sh
  ```
- **Fedora / RHEL / openSUSE (`.rpm`)**:
  ```sh
  sudo dnf install -y rpm-build gcc gcc-c++ make perl-core pkgconf-pkg-config libxcb-devel libxkbcommon-devel libX11-devel mesa-libGL-devel curl bzip2 unzip
  ./packaging/rpm/build-rpm.sh
  ```
- **Windows (Inno Setup `.exe`)** *(requires MSVC C++ Build Tools + Inno Setup 6)*:
  ```powershell
  cargo build --release --locked --bins
  & "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" packaging\windows\installer.iss
  ```
- **macOS (`.dmg`)** *(requires Xcode Command Line Tools)*:
  ```sh
  ./packaging/macos/build-dmg.sh
  ```

## Command-line client

`furc-cli` connects to the default Furcadia server using either a character name or an account email and password:

```sh
./target/release/furc-cli --name CharacterName --password 'your-password'
```

```sh
./target/release/furc-cli --account you@example.com --password 'your-password' --watch FriendOne,FriendTwo
```

While connected, type chat directly or use `/wh NAME message`, `/who`, `/onln NAME`, `/glook NAME`, `/watch NAME`, `/unwatch NAME`, and `/pounce`. Prefix a raw protocol command with `/raw ` or a backtick. Run `furc-cli --help` for options such as `--host`, `--port`, and `--timeout-secs`.

## Data and privacy

Local configuration is stored at `~/.config/furcadia-native/config.ini` on Linux/macOS (or `%APPDATA%\furcadia-native\config.ini` on Windows). Downloaded caches and logs are also stored locally. The client connects to Furcadia services for login, game sessions, news, and public assets, and to GitHub to check for newer releases; account credentials are used solely to authenticate with Furcadia.

- On Unix-like systems, `config.ini` is created atomically with owner-only (`0600`) permissions. Avoid sharing your configuration file because it may contain saved credentials.
- External asset and dream downloads are restricted to HTTP/HTTPS with size caps, and dream/portrait archives enforce strict decompression and dimension bounds.
- Because Furcadia's game server uses a legacy/expired TLS certificate, the client displays a clear connection notice in both the GUI and CLI when certificate verification is bypassed for game-server compatibility.

## Project status

Release 3.2.0 makes notification popups configurable. **Settings → Notifications, Popups & Taskbar Flash** now chooses where alerts appear — a **System popup** from the desktop notification service, an **In-app banner** in the client window, or **Both** — along with **Popup urgency** (Low / Normal / Critical), **Popup duration** (0–120 seconds; 0 uses the desktop default), and whether popups only fire while the window is unfocused or in the tray. A **Send test popup** button reports the result, Linux now delivers popups directly over D-Bus so they also work in Flatpak and AppImage sandboxes, and whisper tabs gain an optional 24-hour `HH:MM` timestamp on each line (Settings → Whispers & Chat Behavior).

Release 3.1.1 adds an **Ignores** section to Settings. It lists every furre you have ignored, with a **Remove** button for each and a name field to add one by hand (**Add** or Enter), reading and writing the same persisted list (`ignores=` in `config.ini`) that the player menu, the whisper-tab button, and `ignore` command use. The section also notes that ignoring is one-way: the ignored furre still sees your speech and would have to ignore you back.

Release 3.1.0 adds disconnect alerts when the window is in the system tray or minimized. Unexpected server disconnects, keepalive timeouts, or connection write errors on either the active character tab or any background character tab turn on the tray attention indicator, flash the taskbar, play `offline.wav`, and send a desktop notification (`Disconnected`, naming the character and reason), while intentional manual disconnects remain silent. A new **Alert when disconnected (in tray / minimized)** option (`notify_disconnect`, enabled by default) is available in Settings.

Release 3.1.0 also makes ignoring work. Furcadia keeps its ignore list in the client rather than on the server, so the right-click **Ignore / Unignore** entry, the whisper tab's **Ignore**/**Unignore** button, and `ignore <furre>` now hide that furre's chat and whispers locally — including whisper tabs, logs, and mention alerts — instead of sending a command the server discards. Names match on their alphanumeric shortname, `ignore off` and `list ignores` are handled by the client, and the list is saved in `config.ini` (`ignores=`) so it survives restarts.

Release 3.0.3 fixes the `ignore` command in the chat box. Typing `ignore <furre>` now sends the command to the server instead of speaking it aloud as ordinary chat, multi-word names are sent with the `|` separator the server expects (`ignore Their|Name`) whether typed bare or as `/ignore`, and the command is no longer whispered to the open whisper tab's peer. `ignore off` and `list ignores` continue to work as before.

Release 3.0.2 fixes Character Select for characters whose account color code contains high bytes. The picker now decodes the exact bytes returned by the account character list, so Humans (species 96, stored as byte `0x83`) and other high-byte species show their real species, gender, and portrait instead of a letter placeholder. Codes that an earlier Windows-1252 → UTF-8 round trip had corrupted — a Human reported as an unavailable Digo avatar, for example — are repaired when the character list is read, and the corrected code is written back at login. The login `color` command now sends the character's raw code bytes instead of UTF-8 replacement characters, so signing in can no longer damage a stored appearance, and missing dynamic (Digo) avatar archives are retried against the reported server tree and then the live tree with clearer diagnostics.

Release 3.0.1 is a patch release for the 3.0.0 milestone. The Character Select screen now shows each account character's real appearance before it has been played in this client: species, gender, colors, saved description, costume/Digo avatar species, and custom portrait are read from the account character list, and the species the game server reports in-world is remembered per character for account color codes that only carry colors. The picker no longer substitutes the default Rodent portrait while a species archive is loading, and left-clicking a name in chat now looks at that player (right-click still opens the player menu).

Release 3.0.0 is a milestone release aimed at resolving most of the major reported issues. It adds a downloader (in first-run setup and Settings → Cached Downloads) for Furcadia's default species and avatar patches, maps, DragonSpeak scripts, music, and client sounds with full cache reset/reload and background completion if the setup window is closed. The download is bandwidth-capped, retry-limited, and extracts only runtime assets. This release also adds Wayland-ready Flatpak packaging, per-character mention nicknames, safer first-run defaults, ↻ Refresh portrait and cache updates on the character select screen, and continues the 2.3.0 character, chat, and asset improvements. The full suite passes 125 tests. macOS testers are still needed to exercise the Mac build and report remaining issues.

Thank you to the testers who helped with this release. Your help is greatly appreciated!

This is an independent, actively developed client. Some behavior and asset support may differ from the official Windows client, and compatibility can vary across dreams and custom patches. Please report reproducible bugs or feature requests on [GitHub Issues](https://github.com/morganlowe/native-furcadia/issues) with your OS and relevant log output (never attach passwords or private credentials).

## Credits and license

The desktop interface uses [egui/eframe](https://github.com/emilk/egui). The project also uses `image` for PNG decoding, `lzma-rs` for LZMA decompression, `bzip2-rs` for BZip2 data, and `openssl` for TLS connections. See [`Cargo.toml`](Cargo.toml) for full dependency and license details.

Furcadia and its protocol and assets are associated with Dragon's Eye Productions, Inc. This is an independent community client and is not affiliated with or endorsed by Dragon's Eye Productions. It does not redistribute proprietary game assets.

This software is licensed under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License](LICENSE). Commercial use is not permitted under this license.

<details>
<summary><strong>View Full Acknowledgements, AI Collaborators &amp; Open-Source Stack (Click to expand)</strong></summary>
<br />

### Primary Author &amp; Systems Architecture
- **Morgan Lowe** — Creator, systems architecture, Furcadia protocol &amp; asset reverse-engineering, multi-platform packaging, and engineering direction.
- **Aureus K'Tharr** — Testing, packaging, and UI engineering.

### AI Model Collaborators
- **Google Gemini Models** — Google Antigravity agentic orchestration, Gemini Pro and Gemini Flash for architectural reasoning, UI/protocol implementation, and verification workflows.
- **OpenAI ChatGPT &amp; Codex CLI** — Systems engineering, protocol debugging, refactoring, and core implementation.
- **Anthropic Claude Models** — Deep analytical reasoning, architectural synthesis, and test scaffolding.
- **Proton Lumo** — Privacy-first collaborative peer and debugging partner.

### Core Technologies, Languages &amp; Runtimes
- **Rust Ecosystem:** [Rust](https://www.rust-lang.org/), [`eframe` / `egui`](https://github.com/emilk/egui), `image`, `lzma-rs`, `bzip2-rs`, and `openssl`.
- **Platform Packaging &amp; Tooling:** Arch Linux / CachyOS (`pacman`, `makepkg`), Debian / Ubuntu (`dpkg-deb`), Fedora / RHEL / openSUSE (`rpmbuild`), Flatpak (`flatpak-builder`), Windows (`Inno Setup`), macOS (`.dmg`), and GitHub Actions.

### Reference Dev Machine ("Frank")
| Component | Specification |
| :--- | :--- |
| **System** | ASUS ProArt PX13 (13-inch laptop) |
| **CPU** | AMD Ryzen AI 9 HX 370 (12 cores / 24 threads, Radeon 890M iGPU) |
| **GPU** | NVIDIA GeForce RTX 4050 Laptop GPU (6 GB VRAM) |
| **Memory** | 32 GB System RAM |
| **Storage** | 2 TB NVMe SSD |
| **Operating System** | CachyOS Linux (Arch-based, KDE Plasma) |

</details>

<p align="center">
  <img src="bear-built-logo.png" alt="Bear Built" width="180" />
</p>
