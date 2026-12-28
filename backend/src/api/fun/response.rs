use serde::Serialize;

use crate::api::business_code::BusinessCode;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunApiResponse<T> {
    pub status_code: BusinessCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> FunApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            status_code: BusinessCode::Success,
            message: BusinessCode::message(BusinessCode::Success).to_string(),
            data: Some(data),
        }
    }
}

impl FunApiResponse<()> {
    pub fn success_empty() -> Self {
        Self {
            status_code: BusinessCode::Success,
            message: BusinessCode::message(BusinessCode::Success).to_string(),
            data: None,
        }
    }
}
