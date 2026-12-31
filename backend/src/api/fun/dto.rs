use serde::Deserialize;

use crate::enm::FzuCollegeEnm;

use super::common::{deserialize_opt_roads, deserialize_roads};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateGameReq {
    pub game_name: String,
    pub start_time: String,
    pub end_time: String,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGameReq {
    pub competition_id: String,
    pub game_name: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteGameReq {
    pub competition_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameListReq {
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventReq {
    pub competition_id: String,
    pub event_name: String,
    pub rules: Option<String>,
    pub unit: Option<String>,
    pub sort_direction: Option<i32>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventReq {
    pub competition_id: String,
    pub event_id: Option<i64>,
    pub id: Option<i64>,
    pub event_name: Option<String>,
    pub rules: Option<String>,
    pub unit: Option<String>,
    pub sort_direction: Option<i32>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteEventReq {
    pub event_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventListReq {
    pub competition_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberInput {
    pub name: String,
    pub student_number: String,
    pub college: FzuCollegeEnm,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTeamReq {
    pub competition_id: String,
    pub event_id: i64,
    pub college: FzuCollegeEnm,
    pub team_name: Option<String>,
    pub members: Vec<MemberInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTeamReq {
    pub team_id: i64,
    pub college: Option<FzuCollegeEnm>,
    pub team_name: Option<String>,
    pub members: Option<Vec<MemberInput>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteTeamReq {
    pub team_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamListReq {
    pub event_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamRoadItem {
    pub team_id: i64,
    pub road: i32,
    pub round: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignRoadReq {
    pub event_id: i64,
    pub team_roads: Vec<TeamRoadItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolunteerListReq {
    pub competition_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVolunteerReq {
    pub competition_id: String,
    pub name: String,
    pub student_number: String,
    pub position: String,
    pub password: String,
    #[serde(deserialize_with = "deserialize_roads")]
    pub road: Vec<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateVolunteerReq {
    pub volunteer_id: i64,
    pub name: Option<String>,
    pub student_number: Option<String>,
    pub position: Option<String>,
    pub password: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_roads")]
    pub road: Option<Vec<i32>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteVolunteerReq {
    pub volunteer_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportVolunteerItem {
    pub name: String,
    pub student_number: String,
    pub position: String,
    pub password: String,
    #[serde(deserialize_with = "deserialize_roads")]
    pub road: Vec<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportVolunteersReq {
    pub competition_id: String,
    pub volunteers: Vec<ImportVolunteerItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetResultsReq {
    pub event_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateResultReq {
    pub result_id: i64,
    pub raw_score: Option<f64>,
    pub is_valid: Option<bool>,
    pub invalid_type: Option<String>,
    pub invalid_reason: Option<String>,
    pub is_locked: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolunteerLoginReq {
    pub competition_id: String,
    pub name: String,
    pub student_number: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryCompetitionParams {
    pub student_number: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolunteerEventListReq {
    pub competition_id: String,
    pub round: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResultReq {
    pub event_id: i64,
    pub road: i32,
    pub round: Option<i32>,
    pub raw_score: Option<f64>,
    pub is_valid: Option<bool>,
    pub invalid_type: Option<String>,
    pub invalid_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewResultsReq {
    pub event_id: i64,
    pub round: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmResultsReq {
    pub event_id: i64,
    pub round: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicGameListParams {
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetailParams {
    pub competition_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventResultsParams {
    pub competition_id: String,
    pub event_id: i64,
    pub round: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalPointsParams {
    pub competition_id: String,
}
