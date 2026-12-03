---
name: rog-perf-tuner
description: How to change, verify and commit code in RogPerfTuner (Tauri backend in src-tauri, React UI in src, rog-rgb lighting crate). Use before editing code here, adding a command, event, window, translation, lighting effect or RGB device, running the app, or committing and releasing.
---

# Working on RogPerfTuner

`README.md` ("Development") has the map of the code. This covers what isn't obvious from it.

## Don't break the user's session

- **Starting the app kills the running one.** `acquire_single_instance` sends SIGKILL to the PID in the lock file, so
  `make run`, the binary without arguments and `--dev-mode` stop the installed instance without restoring the hardware
  state. They also share its configuration (`~/.RogPerfTuner`) and change real hardware. Ask first.
- The `rog-rgb` `devices` example writes to the real devices. The application must be closed, so ask first too.
- `make install` cleans the workspace, builds and installs the package. Only on request.
- `make clean` runs `git reset --hard` in `submodules/RccDeckyCompanion`.
- **Pushing to `main` publishes**: the workflow tags the version and updates the AUR packages. Never push without being
  asked.

## Verify

```bash
make lint                                  # eslint --fix, tsc and clippy on both crates
make test                                  # unit tests of both crates, don't touch the hardware
pnpm exec prettier --write <changed .tsx>  # eslint doesn't format
```

There is no rustfmt configuration: don't run `cargo fmt`, follow the surrounding style (about 120 columns).
Tests marked `#[ignore]` need the real environment.

None of this shows the UI. If the app wasn't run, say that the visual result is unchecked.

## Backend and frontend

`src/utils/backend/{models,client,listener}.ts` are generated: never edit them. After changing a command, an event or a
DTO, regenerate them without starting the app:

```bash
cd src-tauri && env -u IN_DEBUG cargo run -q -- --version
```

It prints several `ERROR: ... not supported` lines about types the frontend doesn't use. They are harmless; check the
result with `git diff src/utils/backend`.

- **Command**: in `commands.rs`, registered in `generate_handler!` (`lib.rs`). Service calls block, so wrap them in
  `blocking(...)`.
- **Event**: every `emit` goes in `events.rs`, with a literal name.
- **DTO**: in `src-tauri/src/dto`, without serde renames.
- **Between services**: `utils/event_bus.rs`. Handlers run on the emitting thread; `bridge_events` in `lib.rs` forwards
  to the UI and the tray.
- **Listening from React**: `BackendListener` doesn't tell when it's registered. If an event could be lost between
  mounting and listening, use `listen` directly and read the state afterwards, as in `App.tsx` and `GamesWindow.tsx`.

### Windows

`main` is hidden when closed, `games` and `fans` are created on demand and destroyed. A new window needs:

1. Its `SecondaryWindow` and open function in `src-tauri/src/windows.rs`.
2. Its label in `src-tauri/capabilities/default.json`, or its API calls are rejected.
3. Its view in `WindowView` (`src/components/App.tsx`), wrapped in `WindowLayout` if it has actions.

Wait for pending commands before destroying a window.

### Texts

Every visible text goes in `resources/translations.yaml` with `en`, `es` and `de`. Use `useTranslate()` in React and
`translate` / `translate_with` in Rust.

## Lighting (`rog-rgb`)

The crate doesn't depend on the application, and must not need OpenRGB to build.

- **Effect**: a file in `src/effects` exposing `run(ctx, devices)`, plus its module, its `EffectKind`, its entry in
  `Effect::all()` and its dispatch in `effects/mod.rs`. Loop on `ctx.running()` and sleep with `ctx.sleep`, so it stops
  quickly.
- **Device**: an entry in `src/catalog.rs`, its layout in `src/data` if it needs one, and a driver in `src/drivers` only
  if the protocol is new. Then regenerate the udev rules, which a test compares with the catalog:
  `cargo run --example udev_rules > udev/60-rog-rgb.rules`
- `drivers/golden.txt` was recorded from OpenRGB: if its test fails, fix the driver, not the file. Don't invent protocol
  bytes or product ids; they need a source.
- Keep the OpenRGB attribution (`src/lib.rs`, `README.md`) and the GPL license: protocols and layouts come from it.

## Licenses

The application is GPL-3.0-or-later and `rog-rgb` GPL-2.0-or-later. Check that a new dependency is compatible with the
GPL-3.0. `make licenses` collects the notices of what is distributed. Code or data taken from another project needs its
credit and license in the README.

## Style

- One client, server, effect or component per file. `mod.rs` only holds what its module shares.
- `//!` header in each Rust file. Short comments in English that explain why.
- `// TODO:` comments block commits on `main`.

## Commits

Only when asked. The hook requires `[type] Message`, with type `fix`, `feature`, `docs`, `test`, `chore`, `improve`,
`version`, `changelog` or `refactor`. Message in English, with a bulleted body for large changes. No AI attribution or
co-author lines.

The version lives in three files: change it with `make increase_version`, only when asked.
