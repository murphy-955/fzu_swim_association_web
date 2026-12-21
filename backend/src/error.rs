use axum::http::StatusCode;
use crate::api::business_code::BusinessCode;
use crate::api::response::ApiResponse;
use axum::Json;
use axum::response::{IntoResponse, Response};

#[derive(Debug)]
pub struct ApiError<T> {
    pub status_code: BusinessCode,
    pub message: String,
    pub data: Vec<T>,
}

impl<T> ApiError<T> {
    pub fn new(status_code: BusinessCode, data: Vec<T>) -> Self {
        ApiError {
            status_code,
            message: BusinessCode::message(status_code).to_string(),
            data,
        }
    }

    pub fn internal() -> Self {
        Self::new(BusinessCode::InternalServerError, vec![])
    }
}
impl IntoResponse for ApiError<()> {
    fn into_response(self, ) -> Response {
        let http_status = StatusCode::from_u16(self.status_code.value())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        let mut body = ApiResponse::error(self.status_code, self.data);
        body.message = self.message;

        (http_status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError<()> {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(error = ?error, "数据库操作失败");
        Self::internal()
    }
}

impl From<redis::RedisError> for ApiError<()> {
    fn from(error: redis::RedisError) -> Self {
        tracing::error!(error = ?error, "Redis 操作失败");
        Self::internal()
    }
}
