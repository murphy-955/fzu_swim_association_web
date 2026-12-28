use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{admin_access_token_key, admin_refresh_token_key};
use crate::token::token::{TokenType, decode, extract_refresh_token};
use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use redis::AsyncCommands;
use serde::Deserialize;

/// # 退出登录 `/api/v1/admin/logout`
///
/// 详情见[6.1.2 退出登录](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#612-%E9%80%80%E5%87%BA%E7%99%BB%E5%BD%95)
///
/// # 校验流程
/// - 通过 `extract_refresh_token` 从请求头 `Cookie` 中解析 `refreshToken`，请求体需为 JSON（`token` 字段可选，当前未使用）
/// - 使用 `decode` 校验 JWT 签名与过期时间，并要求 `token_type` 为 `TokenType::AdminRefresh`
/// - 将 `sub` 解析为管理员 ID（`admin_id`）
///
/// # 注销逻辑
/// - 删除 Redis 中该管理员的 refreshToken 记录（`admin_refresh_token_key`）和 accessToken 记录（`admin_access_token_key`），使两类 token 立即失效
///
/// # 返回值
/// - 成功：HTTP 200，业务状态码 `Success`，`data` 为空数组 `[]`
/// - Cookie 缺失、refreshToken 解码失败/已过期或 `token_type` 非 `AdminRefresh`：返回 HTTP 461（`RefreshTokenInvalid`）
/// - `sub` 解析失败、Redis 操作失败：返回 HTTP 500（`InternalServerError`）
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(_request): Json<LogoutRequest>,
) -> Result<Json<ApiResponse<()>>, ApiError<()>> {
    let refresh_token = match extract_refresh_token(&headers) {
        Some(v) => v,
        None => return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![])),
    };
    let Some(result) = decode(&refresh_token, &state.jwt_secret) else {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    };
    if result.token_type != TokenType::AdminRefresh {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    }
    let admin_id = match result.sub.parse::<i64>() {
        Ok(v) => v,
        Err(_) => return Err(ApiError::new(BusinessCode::InternalServerError, vec![])),
    };
    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let refresh_key = admin_refresh_token_key(admin_id);
    let access_key = admin_access_token_key(admin_id);

    let _: bool = redis_connection.del(refresh_key).await?;
    let _: bool = redis_connection.del(access_key).await?;

    Ok(Json(ApiResponse::success(vec![])))
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    token: Option<String>,
}
