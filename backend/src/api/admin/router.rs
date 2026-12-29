use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::post;

use crate::api::admin::auth::admin_access_auth;
use crate::api::admin::login::login;
use crate::api::admin::logout::logout;
use crate::api::admin::news::{delete_news, publish_news, upload_image, withdraw_deletion_news};
use crate::api::admin::refresh::refresh;
use crate::app::AppState;

pub fn api_v1_admin_router(state: AppState) -> Router<AppState> {
    Router::new().nest("/admin", admin_router(state))
}

/// 挂在 `/api/v1/news` 路径下、但仅管理员可用的接口（路径以接口文档 6.3、6.4 为准），统一走管理员 accessToken 鉴权。
pub fn api_v1_news_admin_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/news/deleteNews", post(delete_news))
        .route("/news/withdrawDeletionNews", post(withdraw_deletion_news))
        .route_layer(middleware::from_fn_with_state(state, admin_access_auth))
        .route(
            "/news/uploadImage",
            post(upload_image).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
}

pub fn admin_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .merge(protected_admin_router(state))
}

/// 需要管理员 accessToken 的路由组：统一经过 `admin_access_auth` 中间件鉴权。
///
/// 后续新增需要管理员登录的接口直接加在这里，handler 内无需再手写 token 校验；
/// 可通过 `Extension(claims): Extension<Claims>` 参数获取已验证的登录信息。
fn protected_admin_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/publishNews", post(publish_news))
        .route_layer(middleware::from_fn_with_state(state, admin_access_auth))
}
