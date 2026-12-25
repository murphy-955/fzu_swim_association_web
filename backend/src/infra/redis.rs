use redis::{Client, RedisResult};

pub type RedisClient = Client;

/// 新闻详情缓存的过期时间（秒）：300 秒（5 分钟）
pub const NEWS_DETAIL_CACHE_TTL_SECS: u64 = 300;
/// 新闻详情缓存的 key 前缀
pub const NEWS_DETAIL_KEY_PREFIX: &str = "news:detail";

/// 管理员 accessToken 的过期时间（秒）：2 小时
pub const ACCESS_TOKEN_TTL_SECS: u64 = 2 * 60 * 60;
/// 管理员 refreshToken 的过期时间（秒）：7 天
pub const REFRESH_TOKEN_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// 生成管理员 accessToken 在 Redis 中的 key（值为当前有效的 accessToken jti），格式：`admin:token:access:{admin_id}`
pub fn admin_access_token_key(admin_id: i64) -> String {
    format!("admin:token:access:{admin_id}")
}

/// 生成管理员 refreshToken 在 Redis 中的 key（值为当前有效的 refreshToken jti），格式：`admin:token:refresh:{admin_id}`
pub fn admin_refresh_token_key(admin_id: i64) -> String {
    format!("admin:token:refresh:{admin_id}")
}

/// 生成新闻详情缓存的 key，格式：`news:detail:{id}`
pub fn news_detail_cache_key(id: i64) -> String {
    format!("{NEWS_DETAIL_KEY_PREFIX}:{id}")
}

pub async fn init_client(redis_url: &str) -> RedisResult<Client> {
    let client = Client::open(redis_url)?;
    Ok(client)
}
