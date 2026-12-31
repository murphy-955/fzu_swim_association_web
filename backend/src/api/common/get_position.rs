use axum::Json;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::api::fun::response::FunApiResponse;
use crate::enm::VolunteerPositionEnm;

#[derive(Debug)]
pub struct PositionNameMap;

impl Serialize for PositionNameMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(VolunteerPositionEnm::ALL.len()))?;
        for position in VolunteerPositionEnm::ALL {
            map.serialize_entry(position.as_str(), position.name())?;
        }
        map.end()
    }
}

/// 获取志愿者岗位枚举（接口 9.2）
pub async fn get_position() -> Json<FunApiResponse<PositionNameMap>> {
    Json(FunApiResponse::success(PositionNameMap))
}