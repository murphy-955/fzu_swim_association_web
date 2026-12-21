use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum BusinessCode {
    Success = 200,
    InternalServerError = 500,
}

impl BusinessCode {
    pub fn value(self) -> u16 {
        self as u16
    }

    pub fn message(self) -> &'static str {
        match self {
            BusinessCode::Success => "成功",
            BusinessCode::InternalServerError => "服务器错误",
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
