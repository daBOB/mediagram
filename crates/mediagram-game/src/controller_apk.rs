//! The Android apps for devices that joined in the browser: Spieltisch, the controller, and
//! Zeichenbrett, Kritzelei's drawing board for a tablet. The Spieltisch TV app leaves both beside the
//! games' log at every night's start, and the phone page links here.

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::server::AppState;

/// The controller's file name in the night's data folder; the Spieltisch app copies it there under this name.
pub(crate) const CONTROLLER_APK: &str = "spieltisch-controller.apk";
/// Zeichenbrett's, beside it.
pub(crate) const BOARD_APK: &str = "zeichenbrett.apk";

/// The two downloads the phone page links to.
pub(crate) fn routes() -> Router<AppState> {
    Router::new().route("/spieltisch.apk", get(serve)).route("/zeichenbrett.apk", get(serve_board))
}

async fn serve(State(state): State<AppState>) -> Response {
    apk(&state, CONTROLLER_APK, "Spieltisch.apk").await
}

async fn serve_board(State(state): State<AppState>) -> Response {
    apk(&state, BOARD_APK, "Zeichenbrett.apk").await
}

/// `file` from beside the log, as a download named `name`; 404 until the app has put it there.
async fn apk(state: &AppState, file: &str, name: &str) -> Response {
    let Some(log) = &state.log else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::fs::read(log.with_file_name(file)).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.android.package-archive".to_owned()),
                (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\"")),
                (header::CACHE_CONTROL, "no-store".to_owned()),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
#[path = "controller_apk_tests.rs"]
mod tests;
