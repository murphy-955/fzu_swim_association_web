use crate::api::common::get_college_detail::get_college_detail;
use crate::api::common::get_cup_activitys::get_cup_activities;
use crate::api::common::get_foul_reason::get_foul_reason;
use crate::api::common::get_position::get_position;
use crate::app::AppState;
use axum::Router;
use axum::routing::get;

pub fn api_v1_common() -> Router<AppState> {
    Router::new().nest("/common", common_router())
}

pub fn api_common() -> Router<AppState> {
    Router::new()
        .nest("/common", common_router())
        .nest("/volunteer", volunteer_common_router())
}

fn common_router() -> Router<AppState> {
    Router::new()
        .route("/getCollegeDetail", get(get_college_detail))
        .route("/cupActivities", get(get_cup_activities))
        .route("/position", get(get_position))
        .route("/foulReason", get(get_foul_reason))
}

fn volunteer_common_router() -> Router<AppState> {
    Router::new().route("/foulReason", get(get_foul_reason))
}
