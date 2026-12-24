use redis::{Client, RedisResult};

pub type RedisClient = Client;

pub const NEWS_DETAIL_CACHE_TTL_SECS: u64 = 300;
pub const NEWS_DETAIL_KEY_PREFIX: &str = "news:detail";

pub fn news_detail_cache_key(id: i64) -> String {
    format!("{NEWS_DETAIL_KEY_PREFIX}:{id}")
}

pub async fn init_client(redis_url: &str) -> RedisResult<Client> {
    let client = Client::open(redis_url)?;
    Ok(client)
}
