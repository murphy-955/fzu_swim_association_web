use crate::error::ApiError;
use crate::infra::redis::{ACCESS_TOKEN_TTL_SECS, REFRESH_TOKEN_TTL_SECS};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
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
