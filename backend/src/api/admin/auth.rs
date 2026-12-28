use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::api::business_code::BusinessCode;
use crate::app::AppState;
use crate::error::ApiError;
use crate::token::token::{TokenType, check, decode};

const MAX_JSON_BODY_BYTES: usize = 2 * 1024 * 1024;

/// `/api/v1/admin` 受保护路由的统一 accessToken 校验中间件。
///
/// token 读取顺序（任一来源非空即可）：
/// 1. 请求头 `Authorization: Bearer <token>`
/// 2. 查询参数 `?token=<token>`
/// 3. JSON 请求体的 `token` 字段（读取后会原样重建 body，不影响下游 `Json<T>` 提取器）
///
/// 校验通过后将 [`Claims`] 写入 request extensions，handler 可用 `Extension(claims): Extension<Claims>` 获取；
/// 未读取到 token、JWT 无效/过期、类型非 `AdminAccess` 或 Redis jti 不匹配时，统一返回 `TokenError`（425）。
pub async fn admin_access_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError<()>> {
    let mut token = extract_header_token(&request).or_else(|| extract_query_token(&request));

    let is_json = request
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("application/json"));

    if token.is_none() && is_json {
        let (parts, body) = request.into_parts();
        let bytes = to_bytes(body, MAX_JSON_BODY_BYTES).await.map_err(|error| {
            tracing::error!(error = ?error, "读取管理员请求体以提取 token 失败");
            ApiError::new(BusinessCode::BadRequest, vec![])
        })?;
        token = serde_json::from_slice::<TokenBody>(&bytes)
            .ok()
            .and_then(|body| body.token);
        request = Request::from_parts(parts, Body::from(bytes));
    }

    let claims = token
        .and_then(|raw| decode(&raw, &state.jwt_secret))
        .filter(|claims| claims.token_type == TokenType::AdminAccess);

    let Some(claims) = claims else {
        return Ok(token_error_response());
    };
    if !check(&claims, &state.redis_client, TokenType::AdminAccess).await {
        return Ok(token_error_response());
    }

    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}

fn extract_header_token(request: &Request) -> Option<String> {
    let value = request.headers().get(AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, token) = value.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("Bearer") {
        let token = token.trim();
        if !token.is_empty() {
            return Some(token.to_string());
        }
    }
    None
}

fn extract_query_token(request: &Request) -> Option<String> {
    request.uri().query()?.split('&').find_map(|pair| {
        pair.strip_prefix("token=")
            .filter(|token| !token.is_empty())
            .map(str::to_string)
    })
}

fn token_error_response() -> Response {
    ApiError::<()>::new(BusinessCode::TokenError, vec![]).into_response()
}

#[derive(Deserialize)]
struct TokenBody {
    token: Option<String>,
}
