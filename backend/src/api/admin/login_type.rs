use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoginType {
    #[serde(rename = "ACCOUNT_SECRET_LOGIN")]
    AccountSecretLogin, // 账号密码登录
    // TODO: (李泽聿 ,2026-12-24 21:55 ,[?]) 我也不知道猴年马月vx的审核才下来._^_^~~
    #[serde(rename = "WECHAT_LOGIN")]
    WechatLogin, // 微信登录
}
