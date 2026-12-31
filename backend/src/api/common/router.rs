use crate::api::common::get_college_detail::get_college_detail;
use crate::app::AppState;
use axum::Router;
use axum::routing::get;

pub fn api_v1_common() -> Router<AppState> {
    Router::new().nest("/common", common_router())
}

fn common_router() -> Router<AppState> {
    Router::new().route("/getCollegeDetail", get(get_college_detail))
}
