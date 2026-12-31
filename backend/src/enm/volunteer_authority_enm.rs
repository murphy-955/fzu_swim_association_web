// Copyright (c) 2026 murphy-955
// Licensed under the MIT License

use std::ops::BitOr;

use serde::{Deserialize, Serialize};

/// 志愿者权限位枚举
///
/// 每个枚举值对应一个独立的权限位，通过按位或（`|`）组合多个权限，
/// 通过按位与（`&`）判断权限位是否包含在组合权限中。
/// 序列化及数据库中存储的值与旧版 Java `VolunteerAuthorityEnum` 的枚举名保持一致。
///
/// 作者：李泽聿
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR")]
pub enum VolunteerAuthorityEnm {
    /// 只能提交1道的成绩（0b1）
    #[serde(rename = "INSERT_ACHIVEMENTS_ONLY_1_ROAD")]
    #[sqlx(rename = "INSERT_ACHIVEMENTS_ONLY_1_ROAD")]
    InsertAchievementsOnly1Road,
    /// 可以修改1~8道的成绩（0b10）
    #[serde(rename = "UPDATE_ALL_ROAD_ACHIVEMENTS")]
    #[sqlx(rename = "UPDATE_ALL_ROAD_ACHIVEMENTS")]
    UpdateAllRoadAchievements,
    /// 只能提交1道的出发违规行为（0b100）
    #[serde(rename = "INSERT_DEPARTURE_FOUL_ONLY_1_ROAD")]
    #[sqlx(rename = "INSERT_DEPARTURE_FOUL_ONLY_1_ROAD")]
    InsertDepartureFoulOnly1Road,
    /// 可以修改1~8道的出发违规行为（0b1000）
    #[serde(rename = "UPDATE_ALL_DEPARTURE_FOUL")]
    #[sqlx(rename = "UPDATE_ALL_DEPARTURE_FOUL")]
    UpdateAllDepartureFoul,
    /// 只能提交1道的到边违规行为（0b10000）
    #[serde(rename = "INSERT_ARRIVAL_FOUL_ONLY_1_ROAD")]
    #[sqlx(rename = "INSERT_ARRIVAL_FOUL_ONLY_1_ROAD")]
    InsertArrivalFoulOnly1Road,
    /// 可以修改1~8道的到边违规行为（0b100000）
    #[serde(rename = "UPDATE_ALL_ARRIVAL_FOUL")]
    #[sqlx(rename = "UPDATE_ALL_ARRIVAL_FOUL")]
    UpdateAllArrivalFoul,
    /// 只能提交1道的转身违规行为（0b1000000）
    #[serde(rename = "INSERT_TURN_FOUL_ONLY_1_ROAD")]
    #[sqlx(rename = "INSERT_TURN_FOUL_ONLY_1_ROAD")]
    InsertTurnFoulOnly1Road,
    /// 可以提交1~8道的转身违规行为（0b10000000）
    #[serde(rename = "INSERT_TURN_FOUL_ALL_ROADS")]
    #[sqlx(rename = "INSERT_TURN_FOUL_ALL_ROADS")]
    InsertTurnFoulAllRoads,
    /// 可以修改1~8道的转身违规行为（0b100000000）
    #[serde(rename = "UPDATE_ALL_TURN_FOUL")]
    #[sqlx(rename = "UPDATE_ALL_TURN_FOUL")]
    UpdateAllTurnFoul,
    /// 可以提交1~8道的游尽违规行为（0b1000000000）
    #[serde(rename = "INSERT_ALL_SWIM_IN_FOUL")]
    #[sqlx(rename = "INSERT_ALL_SWIM_IN_FOUL")]
    InsertAllSwimInFoul,
    /// 可以修改1~8道的游尽违规行为（0b10000000000）
    #[serde(rename = "UPDATE_ALL_SWIM_IN_FOUL")]
    #[sqlx(rename = "UPDATE_ALL_SWIM_IN_FOUL")]
    UpdateAllSwimInFoul,
}

impl VolunteerAuthorityEnm {
    /// 返回该权限对应的权限位掩码
    pub const fn permissions(self) -> u32 {
        match self {
            Self::InsertAchievementsOnly1Road => 0b1,
            Self::UpdateAllRoadAchievements => 0b10,
            Self::InsertDepartureFoulOnly1Road => 0b100,
            Self::UpdateAllDepartureFoul => 0b1000,
            Self::InsertArrivalFoulOnly1Road => 0b10000,
            Self::UpdateAllArrivalFoul => 0b100000,
            Self::InsertTurnFoulOnly1Road => 0b1000000,
            Self::InsertTurnFoulAllRoads => 0b10000000,
            Self::UpdateAllTurnFoul => 0b100000000,
            Self::InsertAllSwimInFoul => 0b1000000000,
            Self::UpdateAllSwimInFoul => 0b10000000000,
        }
    }

    /// 返回该权限的中文描述
    pub const fn description(self) -> &'static str {
        match self {
            Self::InsertAchievementsOnly1Road => "只能提交1道的成绩",
            Self::UpdateAllRoadAchievements => "可以修改1~8道的成绩",
            Self::InsertDepartureFoulOnly1Road => "只能提交1道的出发违规行为",
            Self::UpdateAllDepartureFoul => "可以修改1~8道的出发违规行为",
            Self::InsertArrivalFoulOnly1Road => "只能提交1道的到边违规行为",
            Self::UpdateAllArrivalFoul => "可以修改1~8道的到边违规行为",
            Self::InsertTurnFoulOnly1Road => "只能提交1道的转身违规行为",
            Self::InsertTurnFoulAllRoads => "可以提交1~8道的转身违规行为",
            Self::UpdateAllTurnFoul => "可以修改1~8道的转身违规行为",
            Self::InsertAllSwimInFoul => "可以提交1~8道的游尽违规行为",
            Self::UpdateAllSwimInFoul => "可以修改1~8道的游尽违规行为",
        }
    }

    /// 返回对应的 前端字符串
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InsertAchievementsOnly1Road => "INSERT_ACHIVEMENTS_ONLY_1_ROAD",
            Self::UpdateAllRoadAchievements => "UPDATE_ALL_ROAD_ACHIVEMENTS",
            Self::InsertDepartureFoulOnly1Road => "INSERT_DEPARTURE_FOUL_ONLY_1_ROAD",
            Self::UpdateAllDepartureFoul => "UPDATE_ALL_DEPARTURE_FOUL",
            Self::InsertArrivalFoulOnly1Road => "INSERT_ARRIVAL_FOUL_ONLY_1_ROAD",
            Self::UpdateAllArrivalFoul => "UPDATE_ALL_ARRIVAL_FOUL",
            Self::InsertTurnFoulOnly1Road => "INSERT_TURN_FOUL_ONLY_1_ROAD",
            Self::InsertTurnFoulAllRoads => "INSERT_TURN_FOUL_ALL_ROADS",
            Self::UpdateAllTurnFoul => "UPDATE_ALL_TURN_FOUL",
            Self::InsertAllSwimInFoul => "INSERT_ALL_SWIM_IN_FOUL",
            Self::UpdateAllSwimInFoul => "UPDATE_ALL_SWIM_IN_FOUL",
        }
    }

    /// 通过按位或将多个权限组合为一个权限位掩码
    pub const fn combine(authorities: &[Self]) -> u32 {
        let mut combined = 0;
        let mut i = 0;
        while i < authorities.len() {
            combined |= authorities[i].permissions();
            i += 1;
        }
        combined
    }

    /// 通过按位与判断 `permissions` 中是否包含 `required` 的全部权限位
    pub const fn has_permission(permissions: u32, required: u32) -> bool {
        (permissions & required) == required
    }

    /// 判断给定的组合权限中是否包含当前权限
    pub const fn is_granted_in(self, permissions: u32) -> bool {
        Self::has_permission(permissions, self.permissions())
    }
}

/// 支持 `AuthorityA | AuthorityB` 直接组合为 `u32` 权限位掩码
impl BitOr for VolunteerAuthorityEnm {
    type Output = u32;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.permissions() | rhs.permissions()
    }
}

/// 支持 `AuthorityA | AuthorityB | AuthorityC` 连续组合权限
impl BitOr<VolunteerAuthorityEnm> for u32 {
    type Output = u32;

    fn bitor(self, rhs: VolunteerAuthorityEnm) -> Self::Output {
        self | rhs.permissions()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enm::{FoulEnm, VolunteerPositionEnm};

    #[test]
    fn bitor_combines_authorities() {
        let combined = VolunteerAuthorityEnm::InsertAchievementsOnly1Road
            | VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road
            | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road;
        assert_eq!(combined, 0b1 | 0b100 | 0b10000);
        assert_eq!(
            combined,
            VolunteerAuthorityEnm::combine(&[
                VolunteerAuthorityEnm::InsertAchievementsOnly1Road,
                VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road,
                VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road,
            ])
        );
        assert_eq!(combined, VolunteerPositionEnm::Timer.permissions());
    }

    #[test]
    fn bitand_checks_permissions() {
        let timer_perms = VolunteerPositionEnm::Timer.permissions();
        assert!(VolunteerAuthorityEnm::InsertAchievementsOnly1Road.is_granted_in(timer_perms));
        assert!(VolunteerAuthorityEnm::has_permission(
            timer_perms,
            VolunteerAuthorityEnm::InsertAchievementsOnly1Road.permissions()
                | VolunteerAuthorityEnm::InsertArrivalFoulOnly1Road.permissions()
        ));
        assert!(!VolunteerAuthorityEnm::UpdateAllRoadAchievements.is_granted_in(timer_perms));
        assert!(
            VolunteerPositionEnm::Timer
                .has_authority(VolunteerAuthorityEnm::InsertDepartureFoulOnly1Road)
        );
        assert!(
            !VolunteerPositionEnm::Timer
                .has_authority(VolunteerAuthorityEnm::UpdateAllDepartureFoul)
        );
    }

    #[test]
    fn foul_permission_check_matches_bitmask_overlap() {
        assert!(VolunteerPositionEnm::Timer.can_record_foul(FoulEnm::FalseStart));
        assert!(VolunteerPositionEnm::ExecutivePresident.can_record_foul(FoulEnm::FalseStart));
        assert!(!VolunteerPositionEnm::Starter.can_record_foul(FoulEnm::FalseStart));
        assert!(FoulEnm::FinishNoTouch.can_be_recorded_by(VolunteerPositionEnm::Timer));
        assert!(
            !FoulEnm::FinishNoTouch.can_be_recorded_by(VolunteerPositionEnm::ReintakeInspection)
        );
        assert_eq!(FoulEnm::NoFoul.permissions(), 0b11111111111);
    }

    #[test]
    fn serde_names_keep_java_compatibility() {
        let json =
            serde_json::to_string(&VolunteerAuthorityEnm::InsertAchievementsOnly1Road).unwrap();
        assert_eq!(json, "\"INSERT_ACHIVEMENTS_ONLY_1_ROAD\"");
        let pos = serde_json::to_string(&VolunteerPositionEnm::ExecutivePresident).unwrap();
        assert_eq!(pos, "\"EXECUTIVE_PRESIDENT\"");
        let foul = serde_json::to_string(&FoulEnm::FalseStart).unwrap();
        assert_eq!(foul, "\"FALSE_START\"");
    }
}
