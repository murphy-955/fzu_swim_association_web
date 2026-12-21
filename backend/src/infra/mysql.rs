use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;

pub async fn init_pool(mysql_url: &str) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(mysql_url)
        .await
}
