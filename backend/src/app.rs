use anyhow::Context;
use sqlx::MySqlPool;
use std::env;
use std::sync::Arc;

use crate::infra::redis::RedisClient;
use crate::infra::{mysql, redis};
use crate::risk::sensitive::sensitive::SensitiveFilter;
use crate::router::api_router;
use tracing::error;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct AppState {
    pub mysql_pool: MySqlPool,
    pub redis_client: RedisClient,
    pub sensitive_filter: Arc<SensitiveFilter>,
    pub jwt_secret: String,
}

pub(crate) async fn run() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();

    let mysql_url = env::var("MYSQL_URL").expect("请在项目根目录的.env文件中配置MYSQL_URL");
    let redis_url = env::var("REDIS_URL").expect("请在项目根目录的.env文件中配置REDIS_URL");
    let jwt_secret = env::var("JWT_SECRET").expect("请在项目根目录的.env文件中配置JWT_SECRET");
    let serve_address =
        env::var("SERVER_ADDRESS").expect("请在项目根目录的.env文件中配置SERVER_ADDRESS");
    if !check_server_port(&serve_address) {
        error!(serve_address = %serve_address, "SERVER_ADDRESS配置错误，预期格式为IP:端口，例如127.0.0.1:8080");
        panic!("SERVER_ADDRESS配置错误，请检查");
    }
    let listener = tokio::net::TcpListener::bind(&serve_address).await?;

    let mysql_pool = mysql::init_pool(&mysql_url).await.expect("连接MySQL失败");
    let redis_client = redis::init_client(&redis_url).await.expect("连接Redis失败");
    let sensitive_filter = tokio::task::spawn_blocking(|| {
        SensitiveFilter::from_dict_text(include_str!("../../resource/sensitive_words.txt"))
    })
    .await
    .expect("敏感词库初始化任务失败");
    let state = AppState {
        mysql_pool,
        redis_client,
        sensitive_filter: Arc::new(sensitive_filter),
        jwt_secret,
    };
    let app = api_router().with_state(state);
    axum::serve(listener, app).await.context("启动服务器失败")?;
    Ok(())
}

/// 检查服务器端口配置是否合法
/// 必须是合法的IP地址和端口号，格式为IP:端口，例如127.0.0.1:8080
///
/// 如：`8080`返回`false`
fn check_server_port(add: &str) -> bool {
    let parts: Vec<&str> = add.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let ip = parts[0];
    let port = parts[1];
    ip.parse::<std::net::IpAddr>().is_ok() && port.parse::<u16>().is_ok()
}
