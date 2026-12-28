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
    pub(crate) fn check_text(&self, filter: Arc<SensitiveFilter>) -> Option<&str> {
        let txt = *&self.data.as_deref().unwrap_or_default();
        filter.find_first(txt)
    }

    fn check_image(&self) -> bool {
        todo!()
    }

    fn check_video(&self) -> bool {
        todo!()
    }

    /// 校验微信公众号
    ///
    /// 1. `type` 必须是 `NewsContentType::WechatOfficialAccount`
    /// 2. `data` 必须存在且格式必须为长度==22且符合`[A-Za-z0-9]+`
    ///
    pub(crate) fn check_wechat_official_account(&self) -> bool {
        if self.news_type != NewsContentType::WechatOfficialAccount {
            return false;
        }
        self.data.as_deref().map_or(false, |token| {
            token.len() == 22 && token.bytes().all(|b| b.is_ascii_alphanumeric())
        })
    }
}
