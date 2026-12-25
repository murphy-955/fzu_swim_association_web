use crate::api::admin::login_type::LoginType;
use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{
    ACCESS_TOKEN_TTL_SECS, REFRESH_TOKEN_TTL_SECS, admin_access_token_key, admin_refresh_token_key,
};
use crate::token::token::{TokenType, generate_token};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, header};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<AdminLoginRequest>,
) -> Result<(HeaderMap, Json<ApiResponse<AdminLoginResponse>>), ApiError<()>> {
    let admin_id = match request.login_type {
        LoginType::AccountSecretLogin => {
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM manager 
                    WHERE user_name = ? AND password = ?",
            )
            .bind(&request.user_name)
            .bind(&request.password)
            .fetch_optional(&state.mysql_pool)
            .await?
        }
        LoginType::WechatLogin => return wechat_login().await,
    };

    let Some(admin_id) = admin_id else {
        return Err(ApiError::new(BusinessCode::LoginFailed, vec![]));
    };

    let (access_token, access_jti) =
        generate_token(admin_id, TokenType::AdminAccess, &state.jwt_secret)?;
    let (refresh_token, refresh_jti) =
        generate_token(admin_id, TokenType::AdminRefresh, &state.jwt_secret)?;

    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let _: bool = redis_conn
        .set_ex(
            admin_access_token_key(admin_id),
            &access_jti,
            ACCESS_TOKEN_TTL_SECS,
        )
        .await?;
    let _: bool = redis_conn
        .set_ex(
            admin_refresh_token_key(admin_id),
            &refresh_jti,
            REFRESH_TOKEN_TTL_SECS,
        )
        .await?;

    let cookie = format!(
        "refreshToken={refresh_token}; Path=/api/v1/admin; Max-Age={REFRESH_TOKEN_TTL_SECS}; HttpOnly; SameSite=Strict"
    );
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|error| {
            tracing::error!(error = ?error, "构造 refreshToken Cookie 失败");
            ApiError::internal()
        })?,
    );

    Ok((
        headers,
        Json(ApiResponse::success(vec![AdminLoginResponse {
            token: access_token.clone(),
            access_token,
        }])),
    ))
}

pub async fn wechat_login()
-> Result<(HeaderMap, Json<ApiResponse<AdminLoginResponse>>), ApiError<()>> {
    todo!("wechat_login待实现")
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AdminLoginResponse {
    token: String,
    access_token: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AdminLoginRequest {
    login_type: LoginType,
    user_name: String,
    password: String,
}
