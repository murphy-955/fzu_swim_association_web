use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{ACCESS_TOKEN_TTL_SECS, admin_access_token_key};
use crate::token::token::{TokenType, check, decode, generate_token};
use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use redis::AsyncCommands;
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

pub async fn refresh(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<RefreshResponse>>, ApiError<()>> {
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
    let checked = check(refresh_token, &state.jwt_secret, &state.redis_client).await;
    if !checked {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    }
    let Some(claims) = decode(refresh_token, &state.jwt_secret) else {
        return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
    };
    let admin_id = claims
        .sub
        .parse::<i64>()
        .map_err(|_| ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]))?;

    let (new_access_token, new_access_jti) =
        generate_token(admin_id, TokenType::AdminAccess, &state.jwt_secret)?;
    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let is_inserted: bool = redis_connection
        .set_ex(
            admin_access_token_key(admin_id),
            &new_access_jti,
            ACCESS_TOKEN_TTL_SECS,
        )
        .await?;
    if !is_inserted {
        return Err(ApiError::new(BusinessCode::InternalServerError, vec![]));
    }
    Ok(Json(ApiResponse::success(vec![RefreshResponse {
        access_token: new_access_token,
    }])))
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
