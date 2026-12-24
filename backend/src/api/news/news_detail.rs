use super::news_content_type::NewsContentType;
use crate::risk::sensitive::sensitive::SensitiveFilter;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize,FromRow)]
pub struct NewsDetail {
    pub data: Option<String>,
    pub url: Option<String>,
    pub preview: Option<String>,
    #[serde(rename = "type")]
    pub news_type: NewsContentType,
}

impl NewsDetail {
    fn check_text(&self, filter: Arc<SensitiveFilter>) -> Option<&str> {
        let txt = *&self.data.as_deref().unwrap_or_default();
        filter.find_first(txt)
    }

    fn check_image(&self) -> bool {
        todo!()
    }

    fn check_video(&self) -> bool {
        todo!()
    }

    fn check_wechat_official_account(&self) -> bool {
        todo!()
    }
}
