use crate::api::business_code::BusinessCode;
use crate::app::AppState;
use crate::error::ApiError;
use crate::token::token::{TokenType, check, decode};
use axum::Json;
use axum::extract::multipart::MultipartError;
use axum::extract::{Multipart, State};
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderMap, StatusCode};
use serde::Serialize;
use std::path::PathBuf;
use uuid::Uuid;
use crate::api::response::ApiResponse;

const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;

const WEBP_LOSSLESS: bool = false;
const WEBP_QUALITY: f32 = 80.0;
const WEBP_METHOD: i32 = 4;

pub async fn upload_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<ApiResponse<UploadImageResponse>>, ApiError<()>> {
    let mut form_token: Option<String> = None;
    let mut image: Option<(String, axum::body::Bytes)> = None;

    while let Some(field) = multipart.next_field().await.map_err(multipart_error)? {
        match field.name() {
            Some("token") => {
                let text = field.text().await.map_err(multipart_error)?;
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    form_token = Some(trimmed.to_string());
                }
            }
            Some("file") if image.is_none() => {
                let ext = field
                    .file_name()
                    .and_then(|name| name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()))
                    .map(|ext| if ext == "jpeg" { "jpg".to_string() } else { ext })
                    .ok_or_else(|| unprocessable("图片文件名缺少扩展名"))?;

                if !matches!(ext.as_str(), "webp" | "jpg" | "png") {
                    return Err(unprocessable("仅支持 webp、jpg、png 格式的图片"));
                }

                let bytes = field.bytes().await.map_err(multipart_error)?;
                image = Some((ext, bytes));
            }
            _ => {}
        }
    }

    let token = form_token
        .or_else(|| extract_bearer_token(&headers))
        .ok_or_else(|| ApiError::new(BusinessCode::TokenError, vec![]))?;
    verify_admin_token(&state, &token).await?;

    let (_, bytes) = image.ok_or_else(|| bad_request("缺少 file 文件字段"))?;
    if bytes.is_empty() {
        return Err(unprocessable("图片内容不能为空"));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(unprocessable("图片大小不能超过 10MB"));
    }

    let webp_bytes = tokio::task::spawn_blocking(move || {
        let img = image::load_from_memory(bytes.as_ref())
            .map_err(|_| unprocessable("图片解码失败，不是有效的图片文件"))?;
        let rgba = img.to_rgba8();
        let encoder = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());

        let mut config = webp::WebPConfig::new().map_err(|_| ApiError::internal())?;
        config.lossless = i32::from(WEBP_LOSSLESS);
        config.quality = WEBP_QUALITY;
        config.method = WEBP_METHOD;
        config.thread_level = 1;

        encoder
            .encode_advanced(&config)
            .map(|data| data.to_vec())
            .map_err(|error| {
                tracing::error!(error = ?error, "图片编码 WebP 失败");
                ApiError::internal()
            })
    })
    .await
    .map_err(|error| {
        tracing::error!(error = ?error, "图片转 WebP 任务失败");
        ApiError::internal()
    })??;

    let uuid = Uuid::new_v4();
    let dir = image_dir();
    let ext = "webp";

    tokio::fs::create_dir_all(&dir).await.map_err(|error| {
        tracing::error!(path = ?dir, error = ?error, "创建图片目录失败");
        ApiError::internal()
    })?;

    let path = dir.join(format!("{}.{}", uuid.simple(), ext));
    tokio::fs::write(&path, &webp_bytes).await.map_err(|error| {
        tracing::error!(path = ?path, error = ?error, "保存新闻图片失败");
        ApiError::internal()
    })?;

    let data = Vec::from_iter([UploadImageResponse {
        url: format!(
            "/api/v1/news/getNewsImage?uuid={}&type={}",
            uuid.simple(),
            ext
        ),
    }]);
    Ok(Json(
        ApiResponse::success(data)
    ))
}

async fn verify_admin_token(state: &AppState, token: &str) -> Result<(), ApiError<()>> {
    let claims = decode(token, &state.jwt_secret)
        .filter(|claims| claims.token_type == TokenType::AdminAccess)
        .ok_or_else(|| ApiError::new(BusinessCode::TokenError, vec![]))?;

    if !check(&claims, &state.redis_client, TokenType::AdminAccess).await {
        return Err(ApiError::new(BusinessCode::TokenError, vec![]));
    }
    Ok(())
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

fn image_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../imgs")
}

fn multipart_error(error: MultipartError) -> ApiError<()> {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return unprocessable("图片大小不能超过 10MB");
    }
    tracing::error!(error = ?error, "解析上传图片 multipart 失败");
    bad_request("multipart/form-data 格式错误")
}

fn bad_request(message: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::BadRequest, vec![]);
    err.message = message.into();
    err
}

fn unprocessable(message: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::UnprocessableEntity, vec![]);
    err.message = message.into();
    err
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageResponse {
    url: String,
}
