<div align="center">

<img src="assets/images/coyote-icone.svg" alt="Coyote icon" width="128" />

# Coyote

**The news you chose, once a day, in a card that knows when to leave.**

A small news reader for the Linux desktop. It lives in your panel, checks your
sites every morning and can read whole articles aloud.

[![Rust](https://img.shields.io/badge/Rust-1.90+-4B3F86?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Tauri](https://img.shields.io/badge/Tauri-2-5A4A93?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![React](https://img.shields.io/badge/React-19-B8648F?style=flat-square&logo=react&logoColor=white)](https://react.dev)
[![COSMIC](https://img.shields.io/badge/COSMIC-applet-FF8B52?style=flat-square)](https://system76.com/cosmic)

[Features](#features) · [Install](#install) · [Usage](#usage) · [Architecture](#architecture) · [Development](#development)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screenshot-dark.png" />
  <img src="docs/images/screenshot-light.png" alt="Coyote's news list next to its settings screen" width="760" />
</picture>

</div>

## Why

Feeds are endless. Coyote is not. You pick the sites, it brings a short list
once a day, and when you reach the end you are done. No accounts, no ranking,
no infinite scroll.

## Features

- 🌅 **One edition a day.** The day starts at 5 a.m., with a single notification and at most 10, 20 or 30 stories, shared fairly between your sites.
- 🎧 **Listen to the whole article.** Coyote translates it to Brazilian Portuguese and reads all of it, without summarizing. The voice runs on your computer, at the speed you choose. Stop halfway and pick up where you left off.
- 📻 **Morning journal.** Listen to all plays the whole list in order, and prepares the next story while the current one plays. Pause, skip and stop from the bar or the media keys.
- 🌍 **Translated headlines.** Optional, and the original title is one hover away.
- 🐺 **Lives in the panel.** A native applet on COSMIC and a tray icon elsewhere: click to open, click outside to close. The icon changes when there is news, and on COSMIC small bars move while an article is being read.
- 📡 **RSS and Atom.** Paste a site's address and Coyote looks for the feed.
- 🎨 **Light and dark.** Follows the system, or your choice.
- 💬 **English and Brazilian Portuguese.** Detected from the system.

## Install

There are no published packages yet, so Coyote is installed from source, or from
a `.deb` or `.rpm` you build with `just package`. It runs on Ubuntu 22.04,
Debian 12, Pop!_OS 24.04 and newer, Fedora, Arch and openSUSE Tumbleweed.

| Desktop | Window | Opens from |
|---|---|---|
| COSMIC | Next to the panel | Panel applet |
| KDE Plasma, Sway, Hyprland | In the top right corner | System tray |
| GNOME | Regular window | App menu, or the tray with the [AppIndicator](https://extensions.gnome.org/extension/615/appindicator-support/) extension |

> [!NOTE]
> Coyote is used daily on Pop!_OS 24.04 with COSMIC. The other distributions, and
> Sway, were only tested to open the window. KDE Plasma, Hyprland and GNOME should
> work but have not been tested yet, so reports are welcome.

You need [Rust](https://rustup.rs) 1.90+, [Node.js](https://nodejs.org) 20.19+ or
22.12+, [just](https://github.com/casey/just) and these packages:

```sh
# Pop!_OS / Ubuntu / Debian
sudo apt install build-essential just pkg-config libwebkit2gtk-4.1-dev \
  libgtk-layer-shell-dev librsvg2-dev libasound2-dev libxkbcommon-dev libwayland-dev
# Fedora
sudo dnf install just gcc gcc-c++ pkgconf-pkg-config webkit2gtk4.1-devel \
  gtk-layer-shell-devel librsvg2-devel alsa-lib-devel libxkbcommon-devel wayland-devel
# Arch
sudo pacman -S --needed base-devel just webkit2gtk-4.1 gtk-layer-shell librsvg alsa-lib
# openSUSE Tumbleweed
sudo zypper install just gcc gcc-c++ 'pkgconfig(webkit2gtk-4.1)' \
  'pkgconfig(gtk-layer-shell-0)' 'pkgconfig(librsvg-2.0)' 'pkgconfig(alsa)'
```

```sh
git clone https://github.com/boloto1979/coyote.git
cd coyote
just install-local
```

On COSMIC, this also installs the panel applet. To add it, close the **Settings**
window if it is open, open it again, go to **Desktop → Panel → Applets**, choose
**Add applet** and pick **Coyote**.

To get the morning notification without opening the app first, turn on **Start
with the computer** in Coyote's settings.

### Optional: listening and translation

| Feature | Needs |
|---|---|
| Listen | [Claude Code](https://claude.com/claude-code) or [Antigravity CLI](https://antigravity.google/product/antigravity-cli/), signed in, and the voice: `just setup-voice`, or `coyote-setup-voice` if you installed a package |
| Translate titles | [Claude Code](https://claude.com/claude-code) or [Antigravity CLI](https://antigravity.google/product/antigravity-cli/), signed in |

The voice setup needs Python 3 with `venv` and `curl`, and downloads
[Piper](https://github.com/OHF-Voice/piper1-gpl) and a Brazilian Portuguese
voice, about 270 MB. Claude is the default; choose the other in **Settings →
Artificial intelligence**. Both features count toward that plan's usage.

<details>
<summary><strong>Uninstall</strong></summary>

<br />

```sh
just uninstall-local
```

Your sites and settings stay in `~/.local/share/coyote`. Delete that folder to
remove them too.

</details>

## Usage

Open Coyote from the panel, then **Settings → My sites**, and paste the address
of a site you like.

| Key | Action |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | Move between stories |
| <kbd>Enter</kbd> | Open in the browser |
| <kbd>Delete</kbd> | Dismiss |
| <kbd>Ctrl</kbd> + <kbd>Z</kbd> | Undo the last dismissal, for a few seconds |
| <kbd>Ctrl</kbd> + <kbd>R</kbd> | Refresh |
| <kbd>Esc</kbd> | Go back or close |

You can also drag a card sideways to dismiss it, and right click the panel icon
for **Open**, **Refresh** and **Quit**.

## Privacy

Coyote has no server, account or telemetry. Everything is stored in a SQLite
file on your computer. It connects to:

- **your sites**, to read their feeds, icons and the articles you listen to;
- **Claude or Antigravity**, whichever you chose and only if you use it: the text of an article when you press Listen,
  the text of each story in turn when you press Listen to all, and the headlines when Translate titles is on.

## Architecture

The rules live in `core`, which knows nothing about the network, the database or
the screen. Everything else plugs into it, so a new voice, AI or interface is a
new crate instead of a rewrite.

```mermaid
flowchart LR
  applet["applet<br/>COSMIC panel"] -- D-Bus --> desktop["desktop<br/>Tauri + React"]
  cli["cli"] --> core
  desktop --> core(["core<br/>rules and ports"])
  feeds["feeds<br/>RSS and Atom"] --> core
  store["store<br/>SQLite"] --> core
  narrator["narrator<br/>Claude, Antigravity"] --> core
  voice["voice<br/>Piper"] --> core
```

| Path | What is inside |
|---|---|
| `crates/core` | Daily edition, limits, schedule and the ports the others implement |
| `crates/feeds` | Finds and reads feeds, extracts article text |
| `crates/store` | SQLite storage and migrations |
| `crates/narrator` | Prepares articles for reading and translates headlines |
| `crates/voice` | Turns text into audio |
| `crates/process` | Runs external programs with a time limit |
| `crates/locale` | Picks the language and serves the texts |
| `crates/desktop` | Window, tray, notifications and playback |
| `crates/applet` | Panel button, built with libcosmic |
| `crates/cli` | Command line for development |
| `ui` | React interface |
| `locales` | One JSON file per language, shared by Rust and React |

## Development

| Recipe | What it does |
|---|---|
| `just run` | Builds and opens the app |
| `just demo` | Runs with temporary data and a real notification |
| `just check` | Formatting, Clippy and TypeScript |
| `just test` | All tests |
| `just cli list` | Runs the command line, here listing the stories |
| `just install-local` | Installs into `~/.local` and reopens Coyote in the background |
| `just package` | Tests and builds the `.deb` and `.rpm` into `target/packages`, inside a disposable Docker container |
| `just install-app` | Installs only the app, without the COSMIC applet |

`just run` and `just cli` use your real data. Set `APP_DATA_DIR` for the app, or
pass `--data-dir` to the command line, to work somewhere else.

**Releasing:** set the new `version` in `Cargo.toml`, run `just check` to update
`Cargo.lock`, commit both, then push a tag with the same number, such as `v0.1.0`. GitHub runs the tests, builds the packages and
creates a draft release, which stays private until you publish it.

**Adding a language:** create a file in `locales/`, then add it to `Language` in
`crates/locale`, `LanguageChoice` in `crates/core`, and `text.ts` and
`SettingsView.tsx` in `ui/src`. A test compares the texts of the existing
languages, so extend it to cover yours.

## License

[GPL-3.0-only](LICENSE). The bundled Figtree font is under the
[SIL Open Font License](assets/fontes/OFL.txt).

## Credits

[Tauri](https://tauri.app) · [libcosmic](https://github.com/pop-os/libcosmic) ·
[Piper](https://github.com/OHF-Voice/piper1-gpl) ·
[Figtree](https://github.com/erikdkennedy/figtree)

<sub>COSMIC is a trademark of System76. Claude is a trademark of Anthropic.
Antigravity is a trademark of Google. This project is not affiliated with or
endorsed by any of them.</sub>
