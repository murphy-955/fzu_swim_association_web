use axum::{Router, routing::get};

use super::healthz::healthz;
use crate::app::AppState;

pub fn api_v1_healthz_router() -> Router<AppState> {
    Router::new().route("/healthz", get(healthz))
}
