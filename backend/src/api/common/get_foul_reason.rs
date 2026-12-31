use axum::Json;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::api::fun::response::FunApiResponse;
use crate::enm::FoulEnm;

#[derive(Debug)]
pub struct FoulDescriptionMap;

impl Serialize for FoulDescriptionMap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(FoulEnm::ALL.len()))?;
        for foul in FoulEnm::ALL {
            map.serialize_entry(foul.as_str(), foul.description())?;
        }
        map.end()
    }
}

/// 获取犯规枚举（接口 9.6）
pub async fn get_foul_reason() -> Json<FunApiResponse<FoulDescriptionMap>> {
    Json(FunApiResponse::success(FoulDescriptionMap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[tokio::test]
    async fn foul_reason_ordered_with_common_first_and_groups() {
        let resp = get_foul_reason().await;
        let raw = serde_json::to_string(&resp.0).unwrap();
        let value: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["statusCode"], 200);

        let data = value["data"].as_object().unwrap();
        assert_eq!(data.len(), 94);

        let featured = [
            "START_BEFORE_SIGNAL",
            "FREESTYLE_SWIM_IN_VIOLATION_BODY_TOTALLY_SUBMERGED",
            "FREESTYLE_DID_NOT_TOUCH_WALL",
            "FINISH_NO_TOUCH",
            "ABSTAIN",
        ];
        for (idx, key) in featured.iter().enumerate() {
            let pos = raw.find(&format!("\"{key}\"")).unwrap();
            if idx + 1 < featured.len() {
                let next_pos = raw.find(&format!("\"{}\"", featured[idx + 1])).unwrap();
                assert!(pos < next_pos);
            }
        }

        let group_first = [
            "BUTTERFLY_SWIM_IN_VIOLATION_BOTH_ARMS_SHOULDER_NOT_BOTH_SHOULDER_ACTION",
            "BACKSTROKE_SWIM_IN_VIOLATION_SUPINE_POSITION",
            "BREASTSTROKE_LONG_SWIM_BACK_TO_SHOULDER",
            "FREESTYLE_TURNING_VIOLATION_BODY_NOT_TOUCH_POOL",
            "RELAY_EARLY_TAKEOFF",
            "FALSE_START",
        ];
        let positions: Vec<usize> = group_first
            .iter()
            .map(|k| raw.find(&format!("\"{k}\"")).unwrap())
            .collect();
        let mut sorted = positions.clone();
        sorted.sort_unstable();
        assert_eq!(positions, sorted);
    }
}
