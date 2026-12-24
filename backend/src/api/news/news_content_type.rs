use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq,Eq)]
#[serde(rename_all = "snake_case")]
pub enum NewsContentType {
    Text,
    Image,
    Video,
    WechatOfficialAccount,
}

impl NewsContentType{
    pub fn to_string(&self) -> String {
        match self {
            NewsContentType::Text => "text".to_string(),
            NewsContentType::Image => "image".to_string(),
            NewsContentType::Video => "video".to_string(),
            NewsContentType::WechatOfficialAccount => "wechat_official_account".to_string(),
        }
    }   
}
