use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum BusinessCode {
    Success = 200,
    LoginFailed = 424,
    TokenError = 425,
    RefreshTokenInvalid = 461,
    InternalServerError = 500,
    NotFound = 404,
    BadRequest = 400,
    UnprocessableEntity = 422,
    IncludeSensitiveContent = 451,
}

impl BusinessCode {
    pub fn value(self) -> u16 {
        self as u16
    }

    pub fn message(self) -> &'static str {
        match self {
            BusinessCode::Success => "成功",
            BusinessCode::LoginFailed => "登录失败",
            BusinessCode::TokenError => "Token错误",
            BusinessCode::RefreshTokenInvalid => "RefreshToken无效或已过期",
            BusinessCode::InternalServerError => "服务器错误",
            BusinessCode::NotFound => "鲸鲸,资源被里德鱼给吃了～",
            BusinessCode::BadRequest => "请求参数错误",
            BusinessCode::UnprocessableEntity => "请求参数语义错误",
            BusinessCode::IncludeSensitiveContent => "请求参数包含敏感内容",
        }
    }
}

impl Serialize for BusinessCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u16(self.value())
    }
}
