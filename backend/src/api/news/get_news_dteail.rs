use super::news_detail::NewsDetail;
use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::{NEWS_DETAIL_CACHE_TTL_SECS, news_detail_cache_key};
use axum::Json;
use axum::extract::{Query, State};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// # 获取新闻详情 `/api/v1/news/getDetialNews?id=1`
///
/// 详情见[3.3 获取新闻详情页](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#33-%E8%8E%B7%E5%8F%96%E6%96%B0%E9%97%BB%E8%AF%A6%E6%83%85%E9%A1%B5)
///
/// # 缓存策略
/// - 先查 Redis（key 由 `news_detail_cache_key` 生成），命中且反序列化成功时执行 `EXPIRE` 续期 TTL 后直接返回
/// - 未命中或缓存内容解析失败时查询 MySQL，非空结果写回 Redis 并设置 TTL（`NEWS_DETAIL_CACHE_TTL_SECS`）
/// - 空结果（不存在或已删除）不写入缓存
///
/// # 返回值
/// - 成功：HTTP 200，`data` 为包含新闻详情的数组，`content` 为正文片段数组
/// - 未查到记录：HTTP 200，业务状态码为 `NotFound`，`data` 为空数组
/// - 缺少 `id` 或 `id` 非整数：Query 反序列化失败，返回 HTTP 400
/// - MySQL / Redis 操作失败或缓存序列化失败：返回 HTTP 500（`InternalServerError`）
pub async fn get_news_detail(
    State(state): State<AppState>,
    Query(id): Query<NewsDetailRequest>,
) -> Result<Json<ApiResponse<NewsDetailResponse>>, ApiError<()>> {
    let id = id.id;
    let cache_key = news_detail_cache_key(id);
    let mut redis_conn = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;

    let cached: Option<String> = redis_conn.get(&cache_key).await?;
    if let Some(json) = cached {
        if let Ok(data) = serde_json::from_str::<Vec<NewsDetailResponse>>(&json) {
            let _: bool = redis_conn
                .expire(&cache_key, NEWS_DETAIL_CACHE_TTL_SECS as i64)
                .await?;
            return Ok(Json(ApiResponse::success(data)));
        }
    }

    let data = sqlx::query_as::<_, NewsDetailResponse>(
        r#"
        SELECT title , id , content ,view  , type , deleted ,  DATE_FORMAT(publish_time, '%Y-%m-%d') AS publish_time
        FROM news
        WHERE id = ? AND deleted = false;"#,
    )
    .bind(id)
    .fetch_all(&state.mysql_pool)
    .await?;

    if data.is_empty() {
        return Ok(Json(ApiResponse::error(BusinessCode::NotFound, vec![])));
    }

    let json = serde_json::to_string(&data).map_err(|error| {
        tracing::error!(error = ?error, "新闻详情缓存序列化失败");
        ApiError::internal()
    })?;
    let _: bool = redis_conn
        .set_ex(&cache_key, json, NEWS_DETAIL_CACHE_TTL_SECS)
        .await?;

    Ok(Json(ApiResponse::success(data)))
}

#[derive(Deserialize, Debug)]
pub struct NewsDetailRequest {
    id: i64,
}

#[derive(Serialize, Deserialize, FromRow, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewsDetailResponse {
    view: i32,
    title: String,
    id: i64,
    publish_time: String,
    content: sqlx::types::Json<Vec<NewsDetail>>,
}
