mod infra;
mod app;
mod router;
mod api;
mod enm;
mod error;
mod risk;
mod token;

/// TODO: (李泽聿 ,2026-12-25 20:27 ,[2027-1-10]) EO CDN响应头待添加
#[tokio::main]
async fn main() -> anyhow::Result<()>{
    app::run().await
}