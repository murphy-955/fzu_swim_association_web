use axum::Router;

use crate::api::healthz::api_v1_healthz_router;
use crate::app::AppState;

pub fn api_router() -> Router<AppState> {
    Router::new().nest("/api/v1", api_v1_router())
}

fn api_v1_router() -> Router<AppState> {
    Router::new().merge(api_v1_healthz_router())
}
