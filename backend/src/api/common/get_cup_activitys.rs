use crate::api::response::ApiResponse;
use crate::enm::ActivityTypesEnm;
use crate::error::ApiError;
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CupActivityVo {
    #[serde(rename = "enum")]
    pub activity_type: String,
    pub name: &'static str,
}

/// 返回顺序说明：
/// 1. 项目类别优先：蝶泳 → 仰泳 → 蛙泳 → 自由泳 → 混合泳（个人项目）→ 奥运标准接力 → 非奥运项目；
/// 2. 同一类别内距离先短后长；
/// 3. 同一距离先男后女，男女混合项目排在女子之后；
/// 4. 奥运标准接力按 自由泳接力（4×100、4×200）→ 混合泳接力（4×100）排列；
///    非奥运项目均为 4×50 米，按 自由泳接力 → 混合泳接力 排列，每组内均按男、女、男女混合排序。
const ORDERED_ACTIVITIES: [ActivityTypesEnm; 47] = [
    // 蝶泳：50m、100m、200m
    ActivityTypesEnm::ManButterfly50m,
    ActivityTypesEnm::WomanButterfly50m,
    ActivityTypesEnm::ManButterfly100m,
    ActivityTypesEnm::WomanButterfly100m,
    ActivityTypesEnm::ManButterfly200m,
    ActivityTypesEnm::WomanButterfly200m,
    // 仰泳：50m、100m、200m
    ActivityTypesEnm::ManBackstroke50m,
    ActivityTypesEnm::WomanBackstroke50m,
    ActivityTypesEnm::ManBackstroke100m,
    ActivityTypesEnm::WomanBackstroke100m,
    ActivityTypesEnm::ManBackstroke200m,
    ActivityTypesEnm::WomanBackstroke200m,
    // 蛙泳：50m、100m、200m
    ActivityTypesEnm::ManBreaststroke50m,
    ActivityTypesEnm::WomanBreaststroke50m,
    ActivityTypesEnm::ManBreaststroke100m,
    ActivityTypesEnm::WomanBreaststroke100m,
    ActivityTypesEnm::ManBreaststroke200m,
    ActivityTypesEnm::WomanBreaststroke200m,
    // 自由泳：50m、100m、200m、400m、800m、1500m
    ActivityTypesEnm::ManFreestyle50m,
    ActivityTypesEnm::WomanFreestyle50m,
    ActivityTypesEnm::ManFreestyle100m,
    ActivityTypesEnm::WomanFreestyle100m,
    ActivityTypesEnm::ManFreestyle200m,
    ActivityTypesEnm::WomanFreestyle200m,
    ActivityTypesEnm::ManFreestyle400m,
    ActivityTypesEnm::WomanFreestyle400m,
    ActivityTypesEnm::ManFreestyle800m,
    ActivityTypesEnm::WomanFreestyle800m,
    ActivityTypesEnm::ManFreestyle1500m,
    ActivityTypesEnm::WomanFreestyle1500m,
    // 混合泳（个人）：200m、400m，放在自由泳之后、接力之前
    ActivityTypesEnm::ManMedley200m,
    ActivityTypesEnm::WomanMedley200m,
    ActivityTypesEnm::ManMedley400m,
    ActivityTypesEnm::WomanMedley400m,
    // 奥运标准接力：自由泳接力（4×100m、4×200m）→ 混合泳接力（4×100m），每组内先男后女
    ActivityTypesEnm::MensRelayFreestyle4x100m,
    ActivityTypesEnm::WomenRelayFreestyle4x100m,
    ActivityTypesEnm::MensRelayFreestyle4x200m,
    ActivityTypesEnm::WomenRelayFreestyle4x200m,
    ActivityTypesEnm::MensRelayMedley4x100m,
    ActivityTypesEnm::WomenRelayMedley4x100m,
    ActivityTypesEnm::ManAndWomenRelayMedley4x100m,
    // 非奥运项目（均为 4×50m）：自由泳接力 → 混合泳接力，每组内按男、女、男女混合排序
    ActivityTypesEnm::MensRelayFreestyle4x50m,
    ActivityTypesEnm::WomenRelayFreestyle4x50m,
    ActivityTypesEnm::ManAndWomenRelayFreestyle4x50m,
    ActivityTypesEnm::MensRelayMedley4x50m,
    ActivityTypesEnm::WomenRelayMedley4x50m,
    ActivityTypesEnm::ManAndWomenRelayMedley4x50m,
];

pub async fn get_cup_activities() -> Result<Json<ApiResponse<CupActivityVo>>, ApiError<()>> {
    let list = ORDERED_ACTIVITIES
        .into_iter()
        .map(|activity| {
            let activity_type = serde_json::to_value(activity)
                .expect("ActivityTypesEnm 序列化为字符串")
                .as_str()
                .expect("ActivityTypesEnm 序列化为字符串")
                .to_owned();
            CupActivityVo {
                activity_type,
                name: activity.activity_name(),
            }
        })
        .collect();

    Ok(Json(ApiResponse::success(list)))
}