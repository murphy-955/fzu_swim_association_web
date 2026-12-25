use crate::error::ApiError;
use crate::infra::redis::{
    ACCESS_TOKEN_TTL_SECS, REFRESH_TOKEN_TTL_SECS, RedisClient, admin_refresh_token_key,
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, encode};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    AdminAccess,
    AdminRefresh,
}

/// JWT 载荷（Payload），注意内容是 Base64URL 编码而非加密，禁止存放密码等敏感信息
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// 签发对象（subject）：管理员 ID 的字符串形式，用于识别当前登录的管理员
    pub sub: String,
    /// Token 唯一编号（JWT ID）：与 Redis 中记录的 jti 比对，用于单点登录、刷新轮换和主动注销
    pub jti: String,
    /// 签发时间（issued at）：秒级 Unix 时间戳
    pub iat: usize,
    /// 过期时间（expiration time）：秒级 Unix 时间戳，jsonwebtoken 解码时会自动校验
    pub exp: usize,
    /// 自定义字段，区分 token 类型（access / refresh），防止 refreshToken 被当作 accessToken 使用
    pub token_type: TokenType,
}

/// 签发管理员 JWT（HS256），返回 `(token字符串, jti)`。
///
/// # 参数
/// - `admin_id`：管理员数据库 ID（`manager.id`），会写入 `Claims.sub`（转为字符串）。
/// - `token_type`：Token 类型，决定有效期和 `Claims.token_type`：
///   - `TokenType::AdminAccess`：有效期 2 小时（`ACCESS_TOKEN_TTL_SECS`），用于业务接口鉴权；
///   - `TokenType::AdminRefresh`：有效期 7 天（`REFRESH_TOKEN_TTL_SECS`），用于刷新 token。
/// - `secret`：JWT 签名密钥，传 `AppState` 中的 `state.jwt_secret`（来自环境变量 `JWT_SECRET`）。
///
/// # 返回值
/// - `Ok((jwt, jti))`：`jwt` 为完整 token 字符串，`jti` 为本次签发的唯一编号。
/// - `Err(ApiError)`：签发失败时返回 500 内部错误。
///
/// # 重要：调用后必须将 jti 写入 Redis
/// 本函数只负责生成 JWT，**不会自动写 Redis**。登录/刷新场景下，调用方需自行把 `jti` 按类型存入对应 Redis key
/// 并设置相同 TTL（使用 `admin_access_token_key(admin_id)` / `admin_refresh_token_key(admin_id)` 和 `set_ex`）。
/// 否则后续调用 [`check`] 时会因 Redis 中查不到匹配的 `jti` 而返回 `false`（刷新场景还需把 refreshToken 写入 Cookie 下发给客户端）。
///
/// # 示例
/// ```ignore
/// let (access_token, access_jti) = generate_token(admin_id, TokenType::AdminAccess, &state.jwt_secret)?;
/// let (refresh_token, refresh_jti) = generate_token(admin_id, TokenType::AdminRefresh, &state.jwt_secret)?;
///
/// let mut conn = state.redis_client.get_multiplexed_async_connection().await?;
/// let _: bool = conn.set_ex(admin_access_token_key(admin_id), &access_jti, ACCESS_TOKEN_TTL_SECS).await?;
/// let _: bool = conn.set_ex(admin_refresh_token_key(admin_id), &refresh_jti, REFRESH_TOKEN_TTL_SECS).await?;
/// ```
pub fn generate_token(
    admin_id: i64,
    token_type: TokenType,
    secret: &str,
) -> Result<(String, String), ApiError<()>> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| {
            tracing::error!(error = ?error, "系统时间异常");
            ApiError::internal()
        })?
        .as_secs();
    let ttl = match token_type {
        TokenType::AdminAccess => ACCESS_TOKEN_TTL_SECS,
        TokenType::AdminRefresh => REFRESH_TOKEN_TTL_SECS,
    };
    let jti = Uuid::new_v4().simple().to_string();
    let claims = Claims {
        sub: admin_id.to_string(),
        jti: jti.clone(),
        iat: now as usize,
        exp: (now + ttl) as usize,
        token_type,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|error| {
        tracing::error!(error = ?error, "JWT 签发失败");
        ApiError::internal()
    })?;
    Ok((token, jti))
}

/// 将 JWT 字符串解析（拆包）为 [`Claims`]，同时校验 HS256 签名与 `exp` 过期时间。
///
/// # 参数
/// - `token`：完整的 JWT 字符串（`header.payload.signature`）。
/// - `jwt_secret`：签发时的密钥，传 `&state.jwt_secret`。
///
/// # 返回值
/// - `Some(claims)`：签名正确且未过期，返回解析出的 `Claims`（可读取 `sub`、`jti`、`exp`、`token_type`）。
/// - `None`：格式错误、签名不匹配或已过期。
///
/// # 注意
/// 本函数只做 JWT 自身校验，**不查询 Redis、不比对 `jti`**。需要确认 token 是否因轮换/登出失效时，请用 [`check`]。
///
/// # 示例
/// ```ignore
/// let Some(claims) = decode(refresh_token, &state.jwt_secret) else {
///     return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![])); // 461，由调用方决定
/// };
/// if claims.token_type != TokenType::AdminRefresh {
///     return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![]));
/// }
/// ```
pub fn decode(token: &str, jwt_secret: &str) -> Option<Claims> {
    jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .ok()
    .map(|token_data| token_data.claims)
}

/// 异步校验管理员 token 当前是否有效。
///
/// # 校验内容（依次检查，任一不通过即返回 `false`）
/// 1. JWT 格式、HS256 签名及 `exp` 过期时间是否合法（`jwt_secret` 必须与签发时一致）；
/// 2. 根据 token 内的 `token_type` 自动分流，用 `token.sub` 解析出 `admin_id`，
///    查询 Redis 中对应的 key（access 查 `admin:token:access:{id}`，refresh 查 `admin:token:refresh:{id}`），
///    比对 Redis 中存的 `jti` 与 token 内的 `jti` 是否一致。
///
/// # 返回值与业务码约定
/// - 仅返回 `bool`，不区分具体失败原因，也不决定返回什么业务码。
/// - 若 `false` 是由 Redis 连接/读取异常导致的，也会按无效处理。
/// - 调用方需根据接口场景自行决定 `false` 时的业务响应，例如：
///   - 业务接口鉴权（校验 accessToken）失败时返回 `BusinessCode::TokenError`（425）；
///   - `/admin/refresh` 刷新接口（校验 refreshToken）失败时返回 `BusinessCode::RefreshTokenInvalid`（461）。
///
/// # 调用说明
/// - 该函数是 `async fn`，调用时必须 `.await`。
/// - `jwt_secret` 传 `&state.jwt_secret`，`redis` 传 `&state.redis_client`。
/// - 调用方需自行确保传入的 token 用途与当前接口匹配（例如不要用 accessToken 去调 refresh 接口逻辑；
///   若需要严格区分，可在返回 true 后再核对 Claims 类型，或由业务入口只取对应位置的 token）。
///
/// # 示例
/// ```ignore
/// // 业务接口中校验请求携带的 accessToken
/// if !check(&request.token, &state.jwt_secret, &state.redis_client).await {
///     return Err(ApiError::new(BusinessCode::TokenError, vec![])); // 425，由调用方决定
/// }
///
/// // refresh 接口中校验 Cookie 里的 refreshToken
/// if !check(&refresh_token, &state.jwt_secret, &state.redis_client).await {
///     return Err(ApiError::new(BusinessCode::RefreshTokenInvalid, vec![])); // 461
/// }
/// ```
pub async fn check(token: &str, jwt_secret: &str, redis: &RedisClient) -> bool {
    let Some(claims) = decode(token, jwt_secret) else {
        return false;
    };
    match claims.token_type {
        TokenType::AdminAccess => check_admin_access_token(&claims, redis).await,
        TokenType::AdminRefresh => check_admin_refresh_token(&claims, redis).await,
    }
}

async fn check_admin_access_token(_token: &Claims, _redis: &RedisClient) -> bool {
    todo!()
}

async fn check_admin_refresh_token(token: &Claims, redis: &RedisClient) -> bool {
    let admin_id: i64 = match token.sub.parse() {
        Ok(id) => id,
        Err(_) => return false,
    };
    // 连接 Redis 失败直接 false
    let Ok(mut redis_connection) = redis.get_multiplexed_async_connection().await else {
        return false;
    };
    // GET 失败直接 false
    let Ok(redis_token) = redis_connection
        .get::<_, Option<String>>(admin_refresh_token_key(admin_id))
        .await
    else {
        return false;
    };
    redis_token.as_deref() == Some(token.jti.as_str())
}
