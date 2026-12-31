use axum::Router;

use crate::api::admin::{api_v1_admin_router, api_v1_news_admin_router};
use crate::api::common::{api_common, api_v1_common};
use crate::api::healthz::api_v1_healthz_router;
use crate::api::news::api_v1_news_router;
use crate::app::AppState;

pub fn api_router(state: AppState) -> Router {
    Router::new()
        .nest("/api/v1", api_v1_router(state.clone()))
        .nest("/api", api_common())
        .merge(crate::api::fun::fun_routers(state.clone()))
        .with_state(state)
}

fn api_v1_router(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(api_v1_healthz_router())
        .merge(api_v1_news_router())
        .merge(api_v1_admin_router(state.clone()))
        .merge(api_v1_news_admin_router(state.clone()))
        .merge(api_v1_common())
}
