<div align="center">

<img src="site/assets/console-logo.png" alt="SixteeN — Retroconsole System" width="420">

**A whole Super Nintendo console on your screen — not just a window with the game.**

[![CI](https://github.com/ticianocorral/sixteen/actions/workflows/ci.yml/badge.svg)](https://github.com/ticianocorral/sixteen/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ticianocorral/sixteen?include_prereleases&label=release)](https://github.com/ticianocorral/sixteen/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20Steam%20Deck-555)

[Website](https://ticianocorral.github.io/sixteen/) ·
[Download](https://github.com/ticianocorral/sixteen/releases) ·
[Changelog](CHANGELOG.md) ·
[Technical manual](docs/manual-tecnico.md)

</div>

![Contra III running in SixteeN: the CRT tube on the left, and the console panel on the right with the game logo, the cartridge in the slot and the POWER and RESET switches](site/assets/hero.jpg)

SixteeN is a console-style frontend for the [snes9x](https://www.snes9x.com/)
emulator. Instead of a grid of games and a window, you get the *object*: a CRT
TV, a console with a cartridge slot and real POWER/RESET switches, and a shelf
of boxed games — all driven by gamepad or mouse, on macOS, Windows, Linux and
the Steam Deck.

> [!NOTE]
> **3.0 is out**, with a redesigned living room. 1.x and 2.0 libraries
> keep working as they are — see [Coming from 1.x](#coming-from-1x).

SixteeN is **not a new emulator**: snes9x (the libretro core) runs the games,
and SixteeN is the console, the TV and the living room around it. It's a
personal, non-commercial project.

## Contents

- [What's new in 3.0](#whats-new-in-30)
- [Features](#features)
- [Download](#download)
- [Getting started](#getting-started)
- [The `.sixt` format](#the-sixt-format)
- [Building from source](#building-from-source)
- [Architecture](#architecture)
- [Versioning and licenses](#versioning-and-licenses)

## What's new in 3.0

- **A redesigned room.** New TV, side panel and console, with a bigger game
  picture and the same 4:3 glass on every screen.
- **Everything inside the TV.** The notebook and the save, load, screenshot
  and menu dialogs now open on the tube.
- **Pin more than one.** Pin several screenshots and notes and flip through
  them in the panel.
- **Cheats at a glance.** A light below the console shows how many cheats
  are on, and the Cheat Genius screen can be turned off in the settings.
- **Window buttons everywhere.** Close, minimize and maximize on every screen,
  windowed or fullscreen.

What 2.0 brought:

- **One file per game.** A `.sixt` holds the ROM, box, back cover, logo,
  cartridge art, manual, screenshots and game details. Copy one file and the
  whole game goes with it; saves stay outside, in `saves/<game>/`.
- **Create .sixt from the shelf.** A loose ROM gets a *Create .sixt* button
  that packs it with its art, manual and built-in details in the background.
- **Manuals as images.** Besides PDFs, a manual can be one image per page,
  paged inside the TV with the same reader.
- **A faster shelf.** Covers decode on a worker pool, thumbnails are cached on
  disk and the rows around the visible grid load ahead of time.
- **The `sixt` tool** to pack, edit, list, verify and extract `.sixt` files,
  and **`migrar-2`** to convert a 1.x library in one go.
- **RetroAchievements was removed.** SixteeN no longer needs an account or
  talks to any service besides the core download and update checks.

Full details are in the [changelog](CHANGELOG.md) (Portuguese).

## Features

### The cartridge is a real cartridge

Picking a game on the shelf **inserts the cartridge**: it slides into the slot
with a click, and the console only turns on when you press **POWER**, like the
hardware. **EJECT** only works with the power off. With no cartridge in, the TV
sits on channel 3 static.

![The cartridge going into and out of the console slot](site/assets/cartucho.gif)

Optionally, cartridges can have a **bad contact** (off by default): a black
screen with a hum, garbage tiles built from the ROM's own bytes, or the game
running with scrambled graphics. Eject it, **blow on the contacts** (hold the
button — or blow into the real microphone on a Steam Deck) and try again. Your
save is never touched.

| A bad boot | Blowing the cartridge |
| --- | --- |
| ![Bad contact: the screen full of scrambled tiles](site/assets/glitch.jpg) | ![The cartridge in 3D in front of the TV, with breath and contact meters](site/assets/blow.jpg) |

### A CRT you can pick

The picture goes through Blargg's NTSC filter onto a curved tube with its own
glass, glare and vignette. Pick a **screen look** — RF antenna (default),
Composite, S-Video, RGB / PVM, Trinitron, crisp LCD or black-and-white — and,
separately, the **scanlines and mask** to mix and match. The TV's **MENU**
button adjusts brightness, contrast, color and sharpness in green 90s
on-screen text, applied inside the NTSC filter.

| RF antenna | RGB / PVM | Trinitron | Black & white |
| --- | --- | --- | --- |
| ![RF look](site/assets/look-rf.jpg) | ![PVM look](site/assets/look-pvm.jpg) | ![Trinitron look](site/assets/look-trinitron.jpg) | ![Black and white look](site/assets/look-mono.jpg) |

Small details, all optional: channel 4 really is the neighboring channel, a
faint **burn-in** after hours on one game, the flyback whine, the static hiss,
and the **room light following the time of day** on the glass.

### A shelf that's a piece of furniture

Your games stand on a shelf with their boxes, on the furniture you choose:
**wood**, a **rental-store metal rack**, a **black hi-fi rack**, a **90s
bedroom** or an **arcade**. A game with no art becomes a grey cartridge with a
**hand-written label**.

![The shelf in the wood theme with the game panel: release year, publisher, IGDB rating and HowLongToBeat](site/assets/shelf-wood.jpg)

The side panel shows each game's year, publisher, region, cartridge size, play
time, **IGDB rating** and **HowLongToBeat** times, plus its back cover,
cartridge and **manual paged inside the TV**. Search, favorites, recently
played, a history with time per session, and an optional **tonight's pick**
that suggests a game you haven't touched in a while.

| Rental-store metal rack | 90s bedroom | Arcade |
| --- | --- | --- |
| ![Metal shelf](site/assets/shelf-metal.jpg) | ![Memphis shelf](site/assets/shelf-memphis.jpg) | ![Arcade shelf](site/assets/shelf-arcade.jpg) |

### Offline by design

- **No scraping, no account, no database server.** Year, publisher, region,
  ratings and HowLongToBeat times for 4,268 SNES games are built into the
  binary (from No-Intro, TOSEC, Wikidata and IGDB).
- Art, manuals and screenshots come from **your own files** and live inside
  each `.sixt`.
- A local No-Intro DAT is optional; one button renames ROMs to the No-Intro
  standard and moves saves, notes and art along with them.
- No telemetry. The network is used only for the core download and the
  optional update check.

### 100% gamepad, built for the Steam Deck

Everything works with a controller — shelf, settings, search, screenshot
captions — with an **on-screen keyboard** when you need to type. In game, hold
**Select + Start** for the game menu: save/load state, screenshot, notes,
reset, eject. Players 1 and 2 each get their own mapping, with Xbox,
PlayStation or Nintendo button names.

| Controls | On-screen keyboard |
| --- | --- |
| ![Controls screen with a drawn SNES controller](site/assets/controls.jpg) | ![The on-screen keyboard over the shelf, searching for a game](site/assets/keyboard.jpg) |

On the Steam Deck, SixteeN runs at the native 1280×800 and keeps battery use
low: still screens drop to 20–30 fps, a minimized window draws nothing, and
silent audio streams close so the output can power down.

### And more

- **Notes book** — pausing opens a two-page book: free-text notes and 15
  screenshot slots per game, which you can name and pin to the console panel.
- **Screenshot album** for every game.
- **Cheat Genius** — a 90s-accessory-style cheat screen before the game, with
  each game's cheat list and a pad for your own Game Genie and RAM codes.
- **Console manual** — SixteeN's own 10-page manual, opened inside the TV.
- English and Brazilian Portuguese interface.

## Download

Packages with SDL3 bundled are built for every release on the
[Releases page](https://github.com/ticianocorral/sixteen/releases):

| Platform | Package |
| --- | --- |
| macOS 12+ (Apple silicon) | `SixteeN-<version>-macos.dmg` |
| Windows 10+ (x86_64) | `SixteeN-<version>-windows-x86_64.zip` |
| Linux / Steam Deck (x86_64) | `SixteeN-<version>-linux-x86_64.AppImage` or `.flatpak` |

The builds aren't signed by Apple or Microsoft, so the first launch asks you
to confirm once:

- **macOS:** open the app, then go to *System Settings → Privacy & Security*
  and click **Open Anyway**.
- **Windows:** on the SmartScreen warning, click *More info* → **Run anyway**.

## Getting started

1. **Open SixteeN.** On first launch it creates its data folder:

   | Platform | Data folder |
   | --- | --- |
   | macOS | `~/Library/Application Support/SixteeN` |
   | Linux / Steam Deck | `~/.local/share/SixteeN` (`$XDG_DATA_HOME/SixteeN`) |
   | Linux (Flatpak) | `~/.var/app/io.github.ticianocorral.sixteen/data/SixteeN` (coming from the old `dev.ticianocorral.sixteen` bundle? run [`packaging/flatpak/migrar-de-dev-id.sh`](packaging/flatpak/migrar-de-dev-id.sh)) |
   | Windows | next to the `.exe` |

2. **Install the core.** With no core installed, the home screen offers to
   **download snes9x** (also under *Settings → system*). It comes from this
   project's own GitHub release and is accepted only if its SHA-256 matches the
   hash pinned in the app. SixteeN keeps it up to date.

3. **Add your games.** Put `.sixt` files — or loose `.sfc` / `.smc` / `.zip`
   ROMs — in `roms/`. For loose ROMs, art goes in
   `assets/{cover,backcover,logo,cartridge}/<rom name>.png` and manuals in
   `assets/manual/` (a PDF, or a folder with one image per page). Then press
   **Create .sixt** on the shelf to pack everything into one file.

SixteeN doesn't ship any ROM, BIOS, core or game art: your games are yours. The
[website](https://ticianocorral.github.io/sixteen/#ligar) lists community art
packs.

### Coming from 1.x

Nothing breaks: loose ROMs and the `assets/` folders keep working. Convert one
game at a time with **Create .sixt**, or the whole library at once:

```bash
cargo run --release --bin migrar-2               # shows the plan, changes nothing
cargo run --release --bin migrar-2 -- --aplicar  # migrates
```

Nothing is deleted: loose ROMs move to `backup-2.0/roms/`, art and manuals stay
in `assets/`, and saves don't move.

## The `.sixt` format

A `.sixt` is a small container (magic `SXTN`) made of named blocks, each with
its own CRC32. Large blocks are zstd-compressed when that saves space.

| Block | Contents |
| --- | --- |
| `manifest.json` | title, region, year, original ROM name and hashes |
| `rom` | the ROM, copier header stripped |
| `cover` | cartridge art |
| `box.*`, `backcover.*`, `logo.*` | box, back cover and logo |
| `manual/NNN.jpg` or `manual.pdf` | the manual |
| `screenshots/NN.jpg` | screenshots |
| `infos.json` | year, publisher, genre, players, franchise, description, ratings |

The `sixt` tool works on them from the command line:

```bash
cargo run --release --bin sixt -- pack "Aladdin (USA).sfc" --cover cart.png \
    --add box.png=box.png --add logo.png=logo.png --add-dir manual=manual-pages/
cargo run --release --bin sixt -- list    "Aladdin (USA).sixt"
cargo run --release --bin sixt -- verify  roms/*.sixt
cargo run --release --bin sixt -- add     "Aladdin (USA).sixt" --add backcover.jpg=back.jpg
cargo run --release --bin sixt -- extract "Aladdin (USA).sixt" out/
cargo run --release --bin sixt -- infos   roms/*.sixt   # fill infos.json from the built-in table
```

## Building from source

You need stable Rust and SDL3.

```bash
brew install sdl3          # macOS; on Linux use your distro's SDL3 package
cargo build && cargo test
cargo run --bin sixteen
```

Without SDL3 installed, build it along (needs CMake and a C toolchain):

```bash
cargo build --features sixteen-platform/vendored-sdl
```

`emu-run` runs a single ROM without the rest of the app:

```bash
cargo run --bin emu-run -- --core path/to/snes9x_libretro.dylib --rom game.sfc
```

## Architecture

Four layers in a Cargo workspace; dependencies only point down.

| Layer | Crate | Responsibility |
| --- | --- | --- |
| Presentation | `sixteen-app` | binaries (`sixteen`, `sixt`, `migrar-2`, `emu-run`, `selector`), game loop, shelf, settings |
| Domain | `sixteen-domain` | ROM identification, `.sixt` container, catalog, No-Intro DAT, built-in game info, cheats |
| Emulation | `sixteen-emulation` | libretro core loaded at runtime, run loop |
| Platform | `sixteen-platform` | SDL3: the cabinet (TV, CRT tube, console panel), audio, gamepads |

`sixteen-ntsc` is a separate leaf crate (Blargg's `snes_ntsc`, vendored). The
[technical manual](docs/manual-tecnico.md) and the
[user manual](docs/manual-do-usuario.md) are in Portuguese.

## Versioning and licenses

[SemVer 2.0.0](https://semver.org/): the whole workspace shares one version,
and each release is a `vX.Y.Z` tag (pre-releases like `v2.0.0-beta`) with an
entry in the [changelog](CHANGELOG.md).

SixteeN is [MIT-licensed](LICENSE). snes9x has its own **non-commercial**
license, which is why the core is never bundled and SixteeN stays
non-commercial. Third-party licenses are in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). Box art and commercial
games shown in the screenshots belong to their owners.
