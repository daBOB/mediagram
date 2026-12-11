//! The Android controller app, for phones that joined in the browser: the Spieltisch app leaves it
//! beside the games' log at every night's start, and the phone page links here.
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::server::AppState;

/// Its file name in the night's data folder; the Spieltisch app copies it there under this name.
pub(crate) const CONTROLLER_APK: &str = "spieltisch-controller.apk";

pub(crate) async fn serve(State(state): State<AppState>) -> Response {
    let Some(log) = &state.log else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::fs::read(log.with_file_name(CONTROLLER_APK)).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, "application/vnd.android.package-archive"),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"Spieltisch.apk\""),
                (header::CACHE_CONTROL, "no-store"),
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
