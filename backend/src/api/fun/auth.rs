use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use redis::AsyncCommands;
use serde::Deserialize;

use crate::api::business_code::BusinessCode;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{FUN_VOLUNTEER_TOKEN_TTL_SECS, fun_volunteer_token_key};
use crate::token::token::{TokenType, check, decode, generate_token};

const MAX_JSON_BODY_BYTES: usize = 2 * 1024 * 1024;

pub fn generate_fun_volunteer_token(
    volunteer_id: i64,
    secret: &str,
) -> Result<(String, String), ApiError<()>> {
    generate_token(volunteer_id, TokenType::FunVolunteer, secret)
}

pub async fn save_fun_volunteer_jti(
    state: &AppState,
    volunteer_id: i64,
    jti: &str,
) -> Result<(), ApiError<()>> {
    let mut conn = state.redis_client.get_multiplexed_async_connection().await?;
    let _: bool = conn
        .set_ex(
            fun_volunteer_token_key(volunteer_id),
            jti,
            FUN_VOLUNTEER_TOKEN_TTL_SECS,
        )
        .await?;
    Ok(())
}

pub async fn fun_volunteer_auth(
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
            tracing::error!(error = ?error, "读取趣味运动会志愿者请求体以提取 token 失败");
            ApiError::new(BusinessCode::BadRequest, vec![])
        })?;
        token = serde_json::from_slice::<TokenBody>(&bytes)
            .ok()
            .and_then(|body| body.token);
        request = Request::from_parts(parts, Body::from(bytes));
    }

    let claims = token
        .and_then(|raw| decode(&raw, &state.jwt_secret))
        .filter(|claims| claims.token_type == TokenType::FunVolunteer);

    let Some(claims) = claims else {
        return Ok(token_error_response());
    };
    if !check(&claims, &state.redis_client, TokenType::FunVolunteer).await {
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
