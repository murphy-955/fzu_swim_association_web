use redis::{Client, RedisResult};

pub type RedisClient = Client;

pub async fn init_client(redis_url: &str) -> RedisResult<Client> {
    let client = Client::open(redis_url)?;
    Ok(client)
}
