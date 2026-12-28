use axum::Router;
use axum::routing::post;

use crate::api::admin::login::login;
use crate::api::admin::logout::logout;
use crate::api::admin::news::publish_news;
use crate::api::admin::refresh::refresh;
use crate::app::AppState;

pub fn api_v1_admin_router() -> Router<AppState> {
    Router::new().nest("/admin", admin_router())
}

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/publishNews", post(publish_news))
}
