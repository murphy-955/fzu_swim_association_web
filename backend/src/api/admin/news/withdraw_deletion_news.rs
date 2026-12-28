use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::error::ApiError;
use crate::infra::redis::news_detail_cache_key;
use axum::Json;
use axum::extract::State;
use redis::AsyncTypedCommands;
use serde::Deserialize;

/// # 撤回删除新闻 `/api/v1/news/withdrawDeletionNews`
///
/// 详情见[6.4 撤回删除新闻](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#64-%E6%92%A4%E5%9B%9E%E5%88%A0%E9%99%A4%E6%96%B0%E9%97%BB)
///
/// # 鉴权
/// - 挂载在受保护新闻管理路由组上，由 `admin_access_auth` 中间件统一校验管理员 accessToken（支持 body `token` 字段），handler 内不重复校验
///
/// # 恢复与缓存处理
/// - MySQL：将 `news.deleted` 更新为 `false`，恢复后新闻重新出现在列表与详情查询中
/// - Redis：删除该新闻详情的缓存 key（`news:detail:{id}`），使详情接口回源查询最新状态；缓存未命中时不影响成功返回
/// - EdgeOne CDN：预留节点缓存刷新入口（与删除共用 `purge_news_detail_edgeone_cache`）
///
/// # 返回值
/// - 成功：HTTP 200，`statusCode` 为 200，`data` 为 `[id]`（如 `[1]`）；对未删除的新闻重复撤回视为幂等成功
/// - `id` 对应新闻不存在：业务状态码 `NotFound`（404），`data` 为 `[]`
/// - Token 无效：业务状态码 `TokenError`（425）
/// - MySQL / Redis 操作失败：HTTP 500（`InternalServerError`）
pub async fn withdraw_deletion_news(
    State(state): State<AppState>,
    Json(request): Json<WithdrawDeletionNewsRequest>,
) -> Result<Json<ApiResponse<i64>>, ApiError<()>> {
    let id = request.id;
    let res = sqlx::query(
        r#"
        UPDATE news
        SET deleted = false
        WHERE id = ?"#,
    )
    .bind(id)
    .execute(&state.mysql_pool)
    .await?;

    if res.rows_affected() == 0 {
        super::ensure_news_exists(&state.mysql_pool, id).await?;
    }

    // 删除 Redis 详情缓存，避免恢复前残留的缓存影响回读
    let key = news_detail_cache_key(id);
    let mut redis_connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await?;
    let _: usize = redis_connection.del(&key).await?;

    Ok(Json(ApiResponse::success(vec![id])))
}

#[derive(Debug, Deserialize)]
pub struct WithdrawDeletionNewsRequest {
    id: i64,
}
