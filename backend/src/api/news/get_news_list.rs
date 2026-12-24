use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};

/// # 获取新闻列表`/api/v1/news/getNewsList?page=1&limit=10`
///
/// 详情见[3.2 获取新闻](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#32-%E8%8E%B7%E5%8F%96%E6%96%B0%E9%97%BB)
pub async fn get_news_list(
    State(state): State<AppState>,
    Query(params): Query<NewsListRequest>,
) -> Result<Json<ApiResponse<NewsListResponse>>, ApiError<()>> {
    let page = params.page.unwrap_or_else(|| 1).clamp(1, i64::MAX);
    let limit = params.limit.unwrap_or_else(|| 10).clamp(10, 100);

    let data = sqlx::query_as::<_, NewsListResponse>(
        r#"
        SELECT title , id , DATE_FORMAT(publish_time, '%Y-%m-%d') AS publish_time , view
        FROM news
        WHERE deleted = false
        ORDER BY publish_time DESC
        LIMIT ? OFFSET ?"#,
    )
    .bind(limit)
    .bind((page - 1) * limit)
    .fetch_all(&state.mysql_pool)
    .await?;
    Ok(Json(ApiResponse::success(data)))
}

#[derive(Serialize, Debug, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct NewsListResponse {
    title: String,
    id: i32,
    publish_time: String,
    view: i32,
}

#[derive(Debug, Deserialize)]
pub struct NewsListRequest {
    page: Option<i64>,
    limit: Option<i64>,
}
