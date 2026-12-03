<h1 align="center">
<img src="./resources/icons/icon.svg" alt="RogPerfTuner logo" width="300">
  <br>
  RogPerfTuner
  <br>  
  <p align="center">
    <a href="https://github.com/Emiliopg91/RogPerfTuner/actions/workflows/push.yml"><img src="https://github.com/Emiliopg91/RogPerfTuner/actions/workflows/push.yml/badge.svg" /></a>
    <a href="https://deepwiki.com/Emiliopg91/RogPerfTuner"><img src="https://deepwiki.com/badge.svg" /></a>
    <br>
  </p>
</h1>

## Index

- [Description](#description)

- [Features](#features)

- [Installation](#installation)
  - [AUR](#aur)
  - [Steam and DeckyLoader integration](#steam-and-deckyloader-integration)

- [Development](#development)

- [Compatibility](#compatibility)

- [Attribution](#attribution)

- [License](#license)

## Description

Are you tired of having to manually adjust operating system settings to get the most out of your Asus ROG?

Do you want breathtaking RGB effects on your laptop and peripherals? And with synchronized effects across all your RGBs?

What if I told you you can also integrate with Steam and assign which GPU to use from a graphical interface, and view performance metrics?

RogPerfTuner is here to simplify your life and help you enjoy gaming on your Asus ROG laptop once and for all.

Do you want something similar for Asus Rog Ally/Ally X? Check [AllyDeckyCompanion](https://github.com/Emiliopg91/AllyDeckyCompanion/)

| ![Main Window](./.github/screenshots/main_window.png)     | ![Schedulers](./.github/screenshots/schedulers.png)              |
| --------------------------------------------------------- | ---------------------------------------------------------------- |
| ![Fan curve editor](./.github/screenshots/fan_editor.png) | ![Game configuration editor](./.github/screenshots/game_cfg.png) |

## Features

- [x] Features detected at startup based on your laptop capabilities

- [x] Choose the performance profile that best fits your needs:
  - Smart: Automatically switches between profiles depending on system load.
  - Performance: Maximizes system performance with no compromises.
  - Balanced: The sweet spot between performance and system stress.
  - Quiet: Prioritizes silence and power efficiency by reducing performance.

  Each profile controls:
  - CPU TDP
  - CPU Boost
  - CPU Governor
  - CPU Scheduler
  - GPU Boost
  - GPU Thermal throttling policy
  - Fan curves, customizable via charts
  - Power profile
  - SSD IO scheduler

- [x] RGB control for Asus ROG laptops and peripherics and support for custom AuraSync

- [x] Available RGB effects:
  - **Breathing**: Feel every breath
  - **Dance floor**: Every led dancing at rithm
  - **Digital rain**: Matrix like animation that speeds up as your CPU is more demanded
  - **Drops**: Feel every drop of rain fallin over you
  - **Gaming**: Highlights most used in game keyboard keys
  - **Rainbow wave**: A rainbow sliding on your leds
  - **Spectrum cycle**: A cycle of every color of RGB spectrum
  - **Starry night**: Stars blinking on your devices
  - **Static**: A classic solid color effect

- [x] Select color for the effect (only available on Breathing, Digital Rain and Static effect)

- [x] Allow changing RGB brightness
  - Off
  - Low
  - Medium
  - High

- [x] Limit battery charge threshold to maintain its life-span
  - 100%: If you requires full battery without bothering about its health
  - 75%: If you want big battery capacity saving its health
  - 50%: for laptops that are always connected to AC

- [x] Wrapper to apply optimization to applications (standard and flatpak)

- [x] Steam integration through Decky plugin
  - Interception of game first run to change it's launch option to use our custom wrapper
  - Force use of dGPU or letting Linux select for you
  - Show performance metrics
  - Adjust process CPU and IO priority
  - Support for flatpak added

- [x] Start on boot

## Installation

### AUR

Mainline AUR package is available as **rog-perf-tuner**.

If you prefer bleeding-edge version with latest features, fixes and improvements you can install **rog-perf-tuner-git**.

Install it using your favourite AUR helper and you'll get every dependency installed.

### Steam and DeckyLoader integration

To enable Steam integration, you should install Steam and DeckyLoader previous to the first run of RogPerfTuner. If you've already launched RogPerfTuner you can delete ~/.RogPerfTuner and perform Steam and DeckyLoader installation.

## Development

RogPerfTuner is a [Tauri](https://tauri.app/) application: a Rust backend (`src-tauri`) and a React + MUI
frontend (`src`). Lighting is handled by its own engine, the `rog-rgb` crate, and it ships the
[RccDeckyCompanion](https://github.com/Emiliopg91/RccDeckyCompanion) Decky plugin as a git submodule.

```bash
git submodule update --init --recursive
make run      # builds the bundled assets (first time only) and runs `tauri dev`
make test     # backend unit tests
make lint     # eslint + tsc + clippy
make build    # release binary in src-tauri/target/release
```

Every client, server and lighting effect lives in its own file, grouped in submodules; each `mod.rs` only holds
what its module shares.

| Path                                               | Contents                                                                       |
| -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `src-tauri/src/models`                             | Config (`config.yaml`), profiles, fan curves, socket messages                  |
| `src-tauri/src/clients/file`                       | sysfs/procfs clients (battery, boost, governor, schedulers...)                 |
| `src-tauri/src/clients/file/firmware/asus_armoury` | One file per asus-armoury attribute (PL1/2/3, Nvidia, boot sound, panel OD)    |
| `src-tauri/src/clients/shell`                      | asusctl, scxctl, flatpak                                                       |
| `src-tauri/src/clients/dbus`                       | asusd platform, desktop notifications                                          |
| `src-tauri/src/clients/lib`                        | USB devices (sysfs instead of libudev)                                         |
| `src-tauri/src/clients/unix_socket`                | Decky plugin and running instance clients                                      |
| `src-tauri/src/services`                           | Application, hardware, RGB, performance, Steam, configuration                  |
| `src-tauri/src/servers`                            | Unix socket server                                                             |
| `src-tauri/src/utils`                              | Logger, shell, event bus, translations, files, processes...                    |
| `src-tauri/src/cli.rs`                             | `-p -e -i -d -s -k -m -v -h -r -f --completion`                                |
| `src-tauri/src/commands.rs`, `events.rs`, `dto/`   | Frontend API                                                                   |
| `src-tauri/src/tray.rs`                            | Tray menu                                                                      |
| `src-tauri/src/windows.rs`                         | Main, games and fan curves windows                                             |
| `src/`                                             | React UI (main window, games window with the config editor, fan curves window) |

The lighting engine talks to the devices through `hidraw` and doesn't depend on the application:

| Path                     | Contents                                                                       |
| ------------------------ | ------------------------------------------------------------------------------ |
| `rog-rgb/src/engine.rs`  | Entry point: device detection and running effect                               |
| `rog-rgb/src/effects`    | One file per lighting effect                                                   |
| `rog-rgb/src/catalog.rs` | Supported devices and how to recognize them                                    |
| `rog-rgb/src/drivers`    | One file per protocol, tested against the reports OpenRGB sends (`golden.txt`) |
| `rog-rgb/src/data`       | LED layouts                                                                    |
| `rog-rgb/udev`           | udev rules, generated from the catalog                                         |

```bash
cd rog-rgb
cargo run --example devices                              # lists the connected devices and their LEDs
cargo run --example devices -- "Rainbow wave"            # and runs an effect for 5 seconds
cargo run --example udev_rules > udev/60-rog-rgb.rules   # after changing the catalog
```

`src/utils/backend/{models,client,listener}.ts` are generated by
[`tauri-rs-ts-ipc`](https://crates.io/crates/tauri-rs-ts-ipc) on every debug run, don't edit them. Frontend
types live in `src-tauri/src/dto` (no serde renames) and every `emit` lives in `src-tauri/src/events.rs`.

## Compatibility

- Only tested on Laptops with Intel+Nvidia settings

## Attribution

Thanks to the following for making this application possible:

| Project                                                            | Used for                                                                             | License          |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------------------ | ---------------- |
| [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB/)             | Its device protocols and LED layouts are the base of the lighting engine (`rog-rgb`) | GPL-2.0-or-later |
| [Asusctl](https://gitlab.com/asus-linux/asusctl/)                  | Base for performance profiles, called as an external program                         | MPL-2.0          |
| [MangoHUD](https://github.com/flightlessmango/MangoHud/)           | Shows performance metrics in-game, called as an external program                     | MIT              |
| [Decky loader](https://github.com/SteamDeckHomebrew/decky-loader/) | Allows Steam integration                                                             | GPL-2.0          |
| [Gamemode](https://github.com/FeralInteractive/gamemode/)          | Inspiration about game processes optimizations                                       | BSD-3-Clause     |
| [Bazzite](https://github.com/ublue-os/bazzite/)                    | Thank you because you made Linux gaming beautiful for me                             | Apache-2.0       |

## License

RogPerfTuner is distributed under the [GNU General Public License v3.0 or later](./LICENSE). These parts have their own:

- `rog-rgb`, derived from OpenRGB: [GPL-2.0-or-later](./rog-rgb/LICENSE)
- [RccDeckyCompanion](https://github.com/Emiliopg91/RccDeckyCompanion), the bundled Decky plugin: BSD-3-Clause

The application as a whole can't be GPL-2.0: it links Apache-2.0 libraries, which are only compatible with version 3.

`make licenses` collects the licenses of every library distributed with the application in
`build/THIRD-PARTY-LICENSES`. The package installs it in `/usr/share/licenses`.

RogPerfTuner isn't affiliated with ASUS. ASUS, ROG, TUF Gaming and Aura are trademarks of ASUSTeK Computer Inc.
