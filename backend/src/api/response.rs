use crate::api::business_code::BusinessCode;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    pub status_code: BusinessCode,
    pub message: String,
    pub data: Vec<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: Vec<T>) -> Self {
        Self {
            status_code: BusinessCode::Success,
            message: BusinessCode::message(BusinessCode::Success).to_string(),
            data,
        }
    }

    pub fn error(status_code: BusinessCode, data: Vec<T>) -> Self {
        Self {
            status_code,
            message: BusinessCode::message(status_code).to_string(),
            data
        }
    }
}
