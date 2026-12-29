use crate::api::business_code::BusinessCode;
use crate::error::ApiError;
use axum::body::Bytes;
use axum::extract::Query;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use std::path::PathBuf;
use uuid::Uuid;

/// # 获取新闻图片 `/api/v1/news/getNewsImage?uuid=...&type=webp`
///
/// 详情见[3.4 获取图片](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#34-%E8%8E%B7%E5%8F%96%E5%9B%BE%E7%89%87)
///
/// 支持 `webp`、`jpg`、`png` 三种格式，传入其他格式一律拒绝并返回 404。
///
/// # 请求参数（Query）
/// - `uuid`：图片唯一标识，读取项目根目录 `imgs/` 下的 `{uuid}.{type}` 文件（文件名为 `Uuid::simple()` 格式化的 32 位无横杠十六进制）
/// - `type`：图片格式，允许 `webp` / `jpg` / `png`（大小写敏感）
///
/// # 返回值
/// 直接返回二进制图片流，不使用 JSON 或 `ApiResponse` 包装：
/// - 成功：HTTP 200，响应头 `Content-Type` 为对应图片 MIME、`Cache-Control: public, max-age=86400`，响应体为图片原始字节
/// - 图片文件不存在或 `type` 不在允许范围内：HTTP 404（业务状态码 `NotFound`）
/// - 缺少 `uuid` / `type` 参数，或 `uuid` 不是合法 UUID 字符串：Query 反序列化失败，返回 HTTP 400 Bad Request
/// - 读取文件发生非文件不存在的 IO 错误：HTTP 500（业务状态码 `InternalServerError`）
pub async fn get_news_image(
    Query(request): Query<NewsImageRequest>,
) -> Result<Response, ApiError<()>> {
    let (ext, content_type) = match request.img_type.as_str() {
        "webp" => ("webp", "image/webp"),
        "jpg" => ("jpg", "image/jpeg"),
        "png" => ("png", "image/png"),
        _ => return Err(ApiError::new(BusinessCode::NotFound, vec![])),
    };

    let path = image_dir().join(format!("{}.{}", request.uuid.simple(), ext));
    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ApiError::new(BusinessCode::NotFound, vec![])
        } else {
            tracing::error!(path = ?path, error = ?error, "读取新闻图片失败");
            ApiError::internal()
        }
    })?;

    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        Bytes::from(bytes),
    )
        .into_response())
}

fn image_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../imgs")
}

#[derive(Deserialize)]
pub struct NewsImageRequest {
    uuid: Uuid,
    #[serde(rename = "type")]
    img_type: String,
}
