use super::news_content_type::NewsContentType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NewsDetail {
    pub data: Option<String>,
    pub url: Option<String>,
    pub preview: Option<String>,
    #[serde(rename = "type")]
    pub news_type: NewsContentType,
}

impl NewsDetail {
    fn check_text(&self) -> bool {
        todo!()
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
