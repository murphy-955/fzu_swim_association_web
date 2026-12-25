use axum::Router;
use axum::routing::post;

use crate::api::admin::login::login;
use crate::app::AppState;

pub fn admin_router() -> Router<AppState> {
    Router::new().route("/admin/login", post(login))
}
