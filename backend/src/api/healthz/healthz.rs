use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use axum::Json;
use axum::extract::State;
use serde_json::Value;
use tracing::info;

pub async fn healthz(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Value>>, ApiError<()>> {
    let mysql_check: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&state.mysql_pool)
        .await?;

    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let redis_check: String = redis::cmd("PING")
        .query_async(&mut redis_connection)
        .await?;

    info!("mysql_check: {}, redis_check: {}", mysql_check, redis_check);
    if mysql_check == 1 && redis_check == "PONG" {
        Ok(Json(ApiResponse::success(vec![])))
    } else {
        Err(ApiError::internal())
    }
}
