//! Application windows: the main one lives as long as the application and is only hidden, the games and
//! fan curves ones are created on demand and destroyed when closed. The frontend picks its view by label.

use std::sync::Mutex;

use log::error;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, window::Color};

use crate::{
    dto::games::OpenGameConfig,
    events,
    utils::{constants, translator::translate},
};

const LOG: &str = "Windows";

/// Breeze window color, avoids a white flash while the page loads
const BACKGROUND: Color = Color(0x20, 0x23, 0x26, 0xff);

/// Game waiting to be picked up by the games window, which may still be loading when it's requested
static PENDING_GAME: Mutex<Option<OpenGameConfig>> = Mutex::new(None);

struct SecondaryWindow {
    label: &'static str,
    title: &'static str,
    size: (f64, f64),
    min_size: (f64, f64),
}

const GAMES: SecondaryWindow = SecondaryWindow {
    label: "games",
    title: "game.performance.configuration",
    size: (520.0, 720.0),
    min_size: (460.0, 480.0),
};

const FANS: SecondaryWindow = SecondaryWindow {
    label: "fans",
    title: "edit.fan.profile",
    size: (580.0, 580.0),
    min_size: (480.0, 480.0),
};

fn focus(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

fn open(app: &AppHandle, spec: &SecondaryWindow) {
    if let Some(window) = app.get_webview_window(spec.label) {
        focus(&window);
        return;
    }
    let res = WebviewWindowBuilder::new(app, spec.label, WebviewUrl::default())
        .title(format!("{} | {}", translate(spec.title), constants::APP_NAME))
        .inner_size(spec.size.0, spec.size.1)
        .min_inner_size(spec.min_size.0, spec.min_size.1)
        .background_color(BACKGROUND)
        .center()
        .build();
    if let Err(e) = res {
        error!(target: LOG, "Couldn't open window '{}': {e}", spec.label);
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        focus(&window);
    }
}

pub fn hide_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

pub fn open_games(app: &AppHandle) {
    open(app, &GAMES);
}

pub fn open_fans(app: &AppHandle) {
    open(app, &FANS);
}

/// Opens the games window on the configuration of a game.
pub fn open_game_config(app: &AppHandle, game: OpenGameConfig) {
    *PENDING_GAME.lock().unwrap() = Some(game);
    open(app, &GAMES);
    events::emit_open_game_config(app);
}

pub fn take_pending_game() -> Option<OpenGameConfig> {
    PENDING_GAME.lock().unwrap().take()
}
