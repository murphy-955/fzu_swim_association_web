use super::news_detail::NewsDetail;
use crate::app::AppState;
use axum::extract::State;
use serde::Serialize;

pub async fn get_news_detail(State(state): State<AppState>) {}

#[derive(Serialize,Debug)]
pub struct NewsDetailRequest {
    id: i32,
}

#[derive(Serialize)]
pub struct NewsDetailResponse {
    view: i32,
    title: String,
    id: i32,
    publish_time: String,
    content: Vec<NewsDetail>,
}
