use axum::Router;

use crate::api::admin::api_v1_admin_router;
use crate::api::healthz::api_v1_healthz_router;
use crate::api::news::api_v1_news_router;
use crate::app::AppState;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .nest("/api/v1", api_v1_router())
}

fn api_v1_router() -> Router<AppState> {
    Router::new()
        .merge(api_v1_healthz_router())
        .merge(api_v1_news_router())
        .merge(api_v1_admin_router())
}
