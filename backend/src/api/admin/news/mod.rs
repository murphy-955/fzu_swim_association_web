mod delete_news;
mod publish_news;
mod upload_image;
mod withdraw_deletion_news;

pub(super) use delete_news::delete_news;
pub(super) use publish_news::publish_news;
pub(super) use upload_image::upload_image;
pub(super) use withdraw_deletion_news::withdraw_deletion_news;


use crate::api::business_code::BusinessCode;
use crate::error::ApiError;
use sqlx::MySqlPool;

async fn ensure_news_exists(pool: &MySqlPool, id: i64) -> Result<(), ApiError<()>> {
    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM news WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await?;
    if exists == 0 {
        return Err(ApiError::new(BusinessCode::NotFound, vec![]));
    }
    Ok(())
}
