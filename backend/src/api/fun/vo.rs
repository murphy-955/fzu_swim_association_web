use serde::Serialize;
use sqlx::FromRow;

use crate::enm::FzuCollegeEnm;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionIdVO {
    pub competition_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventIdVO {
    pub event_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamIdVO {
    pub team_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolunteerIdVO {
    pub volunteer_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCountVO {
    pub imported_count: i64,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FunGameListVO {
    pub competition_id: String,
    pub game_name: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageVO<T> {
    pub list: Vec<T>,
    pub total: i64,
}

#[derive(Debug, Serialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FunEventVO {
    pub event_id: i64,
    pub event_name: String,
    pub rules: Option<String>,
    pub unit: Option<String>,
    pub sort_direction: i32,
    pub sort_order: i32,
}

#[derive(Debug, Serialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FunMemberVO {
    pub name: String,
    pub student_number: String,
    pub college: FzuCollegeEnm,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunTeamVO {
    pub team_id: i64,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub road: Option<i32>,
    pub members: Vec<FunMemberVO>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FunVolunteerRow {
    pub volunteer_id: i64,
    pub name: String,
    pub student_number: String,
    pub position: String,
    pub db_road: i8,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunVolunteerVO {
    pub volunteer_id: i64,
    pub name: String,
    pub student_number: String,
    pub position: String,
    pub road: Vec<i32>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FunResultVO {
    pub result_id: i64,
    pub road: i32,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub raw_score: Option<f64>,
    pub is_valid: bool,
    pub invalid_type: Option<String>,
    pub invalid_reason: Option<String>,
    pub ranking: Option<i32>,
    pub points: i32,
    pub is_locked: bool,
    pub round: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunVolunteerLoginVO {
    pub token: String,
    pub position: String,
    pub name: String,
    pub road: Option<i32>,
    pub roads: Vec<i32>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionBriefVO {
    pub id: String,
    pub competition_name: String,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FunVolunteerEventVO {
    pub event_id: i64,
    pub event_name: String,
    pub unit: Option<String>,
    pub round: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunReviewResultVO {
    pub road: i32,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub raw_score: Option<f64>,
    pub is_valid: bool,
    pub invalid_type: Option<String>,
    pub invalid_reason: Option<String>,
    pub temp_ranking: Option<i32>,
    pub temp_points: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunGameDetailVO {
    pub competition_id: String,
    pub game_name: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub status: String,
    pub events: Vec<FunEventVO>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PublicEventResultRow {
    pub road: i32,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub raw_score: Option<f64>,
    pub is_valid: bool,
    pub invalid_type: Option<String>,
    pub ranking: Option<i32>,
    pub points: Option<i32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicEventResultItem {
    pub road: i32,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub raw_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranking: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicEventResultsVO {
    pub event_name: String,
    pub unit: Option<String>,
    pub results: Vec<PublicEventResultItem>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FunTotalPointsVO {
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub total_points: i64,
}
