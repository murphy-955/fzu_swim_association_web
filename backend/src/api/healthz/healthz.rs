use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use axum::Json;
use axum::extract::State;
use serde::Serialize;
use tracing::info;

pub async fn healthz(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<MiddlewareStatus>>, ApiError<()>> {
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
    let mut data = MiddlewareStatus {
        mysql_check: false,
        redis_check: false,
    };
    if mysql_check == 1 {
        data.mysql_check = true;
    }
    if redis_check == "PONG" {
        data.redis_check = true;
    }

    Ok(Json(ApiResponse::success(vec![data])))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MiddlewareStatus {
    mysql_check: bool,
    redis_check: bool,
}
