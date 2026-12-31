// Copyright (c) 2026 murphy-955
// Licensed under the MIT License

use serde::{Deserialize, Serialize};

use super::foul_enm::FoulEnm;
use super::volunteer_authority_enm::VolunteerAuthorityEnm;

/// 志愿者职位枚举
///
/// 每个职位对应一组默认权限，权限值由 [`VolunteerAuthorityEnm`] 按位或组合而成。
///
/// 作者：李泽聿
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
pub enum VolunteerPositionEnm {
    /// 执行总裁
    #[serde(rename = "EXECUTIVE_PRESIDENT")]
    #[sqlx(rename = "EXECUTIVE_PRESIDENT")]
    ExecutivePresident,
    /// 发令员
    #[serde(rename = "STARTER")]
    #[sqlx(rename = "STARTER")]
    Starter,
    /// 计时员
    #[serde(rename = "TIMER")]
    #[sqlx(rename = "TIMER")]
    Timer,
    /// 游泳技术检查员
    #[serde(rename = "TECHNICAL_INSPECTION_OF_SWIMMING_IN")]
    #[sqlx(rename = "TECHNICAL_INSPECTION_OF_SWIMMING_IN")]
    TechnicalInspectionOfSwimmingIn,
    /// 转身检查员
    #[serde(rename = "REINTAKE_INSPECTION")]
    #[sqlx(rename = "REINTAKE_INSPECTION")]
    ReintakeInspection,
    /// 转身检查员长
    #[serde(rename = "REBORN_INSPECTOR")]
    #[sqlx(rename = "REBORN_INSPECTOR")]
    RebornInspector,
    /// 其他
    #[serde(rename = "OTHER")]
    #[sqlx(rename = "OTHER")]
    Other,
}

impl VolunteerPositionEnm {
    /// 全部志愿者职位枚举值
    pub const ALL: &'static [Self] = &[
        Self::ExecutivePresident,
        Self::Starter,
        Self::Timer,
        Self::TechnicalInspectionOfSwimmingIn,
        Self::ReintakeInspection,
        Self::RebornInspector,
        Self::Other,
    ];

    /// 生成 `{ 枚举名: 职位名称 }` 映射
    pub fn name_map() -> std::collections::BTreeMap<&'static str, &'static str> {
        Self::ALL
            .iter()
            .map(|pos| (pos.as_str(), pos.name()))
            .collect()
    }

    /// 返回职位的展示名称
    pub const fn name(self) -> &'static str {
        match self {
            Self::ExecutivePresident => "执行总裁",
            Self::Starter => "发令员",
            Self::Timer => "计时员",
            Self::TechnicalInspectionOfSwimmingIn => "游尽技术检查员",
            Self::ReintakeInspection => "转身检查",
            Self::RebornInspector => "转身检查长",
            Self::Other => "其他",
        }
    }

    /// 返回该职位默认拥有的组合权限位掩码（由各项权限按位或组合）
    pub const fn permissions(self) -> u32 {
        match self {
            Self::ExecutivePresident => {
                VolunteerAuthorityEnm::UpdateAllRoadAchievements.permissions()
                    | VolunteerAuthorityEnm::UpdateAllDepartureFoul.permissions()
                    | VolunteerAuthorityEnm::UpdateAllTurnFoul.permissions()
                    | VolunteerAuthorityEnm::UpdateAllSwimInFoul.permissions()
                    | VolunteerAuthorityEnm::UpdateAllArrivalFoul.permissions()
            }
            Self::Starter => 0,
            Self::Timer => {
                VolunteerAuthorityEnm::InsertAchievementsOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road.permissions()
                    | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
            }
            Self::TechnicalInspectionOfSwimmingIn => {
                VolunteerAuthorityEnm::InsertAllSwimInFoul.permissions()
            }
            Self::ReintakeInspection => {
                VolunteerAuthorityEnm::InsertTurnFoulOnly1Road.permissions()
            }
            Self::RebornInspector => VolunteerAuthorityEnm::InsertTurnFoulAllRoads.permissions(),
            Self::Other => 0,
        }
    }

    /// 返回对应的前端名字符串
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExecutivePresident => "EXECUTIVE_PRESIDENT",
            Self::Starter => "STARTER",
            Self::Timer => "TIMER",
            Self::TechnicalInspectionOfSwimmingIn => "TECHNICAL_INSPECTION_OF_SWIMMING_IN",
            Self::ReintakeInspection => "REINTAKE_INSPECTION",
            Self::RebornInspector => "REBORN_INSPECTOR",
            Self::Other => "OTHER",
        }
    }

    /// 通过按位与判断该职位是否拥有指定的单项权限
    pub const fn has_authority(self, authority: VolunteerAuthorityEnm) -> bool {
        authority.is_granted_in(self.permissions())
    }

    /// 通过按位与判断该职位是否包含 `required` 中的全部权限位
    pub const fn has_permissions(self, required: u32) -> bool {
        VolunteerAuthorityEnm::has_permission(self.permissions(), required)
    }

    /// 通过按位与判断该职位是否有权限提交指定类型的犯规
    pub const fn can_record_foul(self, foul: FoulEnm) -> bool {
        (self.permissions() & foul.permissions()) != 0
    }
}
