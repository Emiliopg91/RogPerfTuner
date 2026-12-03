//! Events sent to the frontend. Every `emit` lives here, with literal event names and typed payloads,
//! so `tauri-rs-ts-ipc` can generate `src/utils/backend/listener.ts` from them.

use tauri::{AppHandle, Emitter};

use crate::dto::app::InitStatus;

/// The backend state changed (profile, effect, battery...), the frontend should reload it.
pub fn emit_state_changed(app: &AppHandle) {
    let _ = app.emit("state_changed", ());
}

pub fn emit_status_changed(app: &AppHandle, status: InitStatus) {
    let _ = app.emit("status_changed", status);
}

/// A game is waiting for the games window, which gets it with `take_pending_game`.
pub fn emit_open_game_config(app: &AppHandle) {
    let _ = app.emit("open_game_config", ());
}

/// The list of games changed (a game started or stopped, or a new one was configured).
pub fn emit_games_changed(app: &AppHandle) {
    let _ = app.emit("games_changed", ());
}
