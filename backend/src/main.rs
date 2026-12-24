mod infra;
mod app;
mod router;
mod api;
mod error;
mod risk;

#[tokio::main]
async fn main() -> anyhow::Result<()>{
    app::run().await
}