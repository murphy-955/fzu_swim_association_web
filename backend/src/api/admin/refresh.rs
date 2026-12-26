use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{
    ACCESS_TOKEN_TTL_SECS, REFRESH_TOKEN_TTL_SECS, admin_access_token_key, admin_refresh_token_key,
};
use crate::token::token::{TokenType, check, decode, generate_token};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, header};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// # 刷新 token `/api/v1/admin/refresh`
///
/// 详情见[6.1.1 刷新 token](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#611-%E5%88%B7%E6%96%B0-token)
///
/// # 校验流程
/// - 从请求头 `Cookie` 中解析 `refreshToken`，无请求体
/// - 校验 JWT 签名与有效期、令牌类型是否为 `AdminRefresh`，并通过 `check` 比对 Redis 中保存的 jti
///
/// # 令牌轮换策略
/// - 重新生成 accessToken 和 refreshToken，通过 Redis 管道以 `SETEX` 覆盖两者对应的 jti 并重置 TTL
/// - 旧 refreshToken 和旧 accessToken 随即失效；新 refreshToken 通过 `HttpOnly` Cookie 下发（`Path=/api/v1/admin; SameSite=Strict`）
///
/// # 返回值
/// - 成功：HTTP 200，`data` 为包含新令牌的数组，元素含 `token`（兼容字段）和 `accessToken`，并携带 `Set-Cookie` 响应头
/// - Cookie 缺失、refreshToken 解码失败、类型不符、jti 校验未通过或 `sub` 非整数：返回业务状态码 `RefreshTokenInvalid`
/// - Redis 操作、JWT 生成或响应头构造失败：返回 HTTP 500（`InternalServerError`）
pub async fn refresh(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(HeaderMap, Json<ApiResponse<RefreshResponse>>), ApiError<()>> {
    let refresh_token = match headers
        .get("cookie")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| {
            s.split(';')
                .map(str::trim)
                .find_map(|kv| kv.strip_prefix("refreshToken="))
        }) {
        Some(v) => v,
        None => return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![])),
    };
    let Some(claims) = decode(refresh_token, &state.jwt_secret) else {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    };
    if claims.token_type != TokenType::AdminRefresh {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    }

    let checked = check(&claims, &state.redis_client, TokenType::AdminRefresh).await;
    if !checked {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    }
    let admin_id = claims
        .sub
        .parse::<i64>()
        .map_err(|_| ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]))?;

    let (new_access_token, new_access_jti) =
        generate_token(admin_id, TokenType::AdminAccess, &state.jwt_secret)?;
    let (new_refresh_token, new_refresh_jti) =
        generate_token(admin_id.clone(), TokenType::AdminRefresh, &state.jwt_secret)?;
    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let _: () = redis::pipe()
        .cmd("SETEX").arg(admin_access_token_key(admin_id)).arg(ACCESS_TOKEN_TTL_SECS).arg(&new_access_jti)
        .cmd("SETEX").arg(admin_refresh_token_key(admin_id)).arg(REFRESH_TOKEN_TTL_SECS).arg(&new_refresh_jti)
        .query_async(&mut redis_connection)
        .await?;

    let mut response_headers = HeaderMap::new();
    let cookie = format!(
        "refreshToken={new_refresh_token}; Path=/api/v1/admin; Max-Age={REFRESH_TOKEN_TTL_SECS}; HttpOnly; SameSite=Strict"
    );
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|e| {
            tracing::error!(error = ?e, "构造 refreshToken Cookie 失败");
            ApiError::internal()
        })?,
    );
    Ok((
        response_headers,
        Json(ApiResponse::success(vec![RefreshResponse {
            access_token: new_access_token,
        }])),
    ))
}

pub struct RefreshResponse {
    access_token: String,
}

impl Serialize for RefreshResponse {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("RefreshResponse", 2)?;
        state.serialize_field("token", &self.access_token)?;
        state.serialize_field("accessToken", &self.access_token)?;
        state.end()
    }
}
