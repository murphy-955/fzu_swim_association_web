use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::news_detail_cache_key;
use axum::Json;
use axum::extract::State;
use redis::AsyncTypedCommands;
use serde::Deserialize;

/// # 删除新闻（逻辑删除） `/api/v1/news/deleteNews`
///
/// 详情见[6.3 删除新闻](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#63-%E5%88%A0%E9%99%A4%E6%96%B0%E9%97%BB)
///
/// # 鉴权
/// - 挂载在受保护新闻管理路由组上，由 `admin_access_auth` 中间件统一校验管理员 accessToken（支持 body `token` 字段），handler 内不重复校验
///
/// # 删除与缓存处理
/// - MySQL：将 `news.deleted` 更新为 `true`（逻辑删除，`getNewsList` / `getDetialNews` 不再返回该新闻）
/// - Redis：删除该新闻详情的缓存 key（`news:detail:{id}`），避免公开详情接口继续返回缓存中的已删内容；缓存 key 不存在时 `DEL` 返回 0 属正常情况，不影响结果
/// - EdgeOne CDN：预留节点缓存刷新入口（见 `purge_news_detail_edgeone_cache`）
///
/// # 返回值
/// - 成功：HTTP 200，`statusCode` 为 200，`data` 为 `[id]`（如 `[1]`）；重复删除已删除的新闻视为幂等成功
/// - `id` 对应新闻不存在：业务状态码 `NotFound`（404），`data` 为 `[]`
/// - Token 无效：业务状态码 `TokenError`（425）
/// - MySQL / Redis 操作失败：HTTP 500（`InternalServerError`）
pub async fn delete_news(
    State(state): State<AppState>,
    Json(request): Json<DeleteNewsRequest>,
) -> Result<Json<ApiResponse<i64>>, ApiError<()>> {
    let id = request.id;
    let mysql_res = sqlx::query(
        r#"
        UPDATE news
        SET deleted = true
        WHERE id = ?"#,
    )
    .bind(id)
    .execute(&state.mysql_pool)
    .await?;

    // MySQL UPDATE 在字段值未变化时 rows_affected 为 0：需确认记录是否存在，区分“已删除（幂等成功）”与“新闻不存在（404）”
    if mysql_res.rows_affected() == 0 {
        super::ensure_news_exists(&state.mysql_pool, id).await?;
    }

    let key = news_detail_cache_key(id);
    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let _: usize = redis_connection.del(&key).await?;

    Ok(Json(ApiResponse::success(vec![id])))
}

#[derive(Deserialize, Debug)]
pub struct DeleteNewsRequest {
    id: i64,
}
