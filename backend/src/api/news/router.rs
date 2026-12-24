use crate::api::news::get_news_dteail::get_news_detail;
use crate::api::news::get_news_image::get_news_image;
use crate::api::news::get_news_list::get_news_list;
use crate::api::news::get_news_video::get_news_video;
use crate::app::AppState;
use axum::{
    Router,
    routing::get,
};

pub fn api_v1_news_router() -> Router<AppState> {
    Router::new().nest("/news", public_news_router())
}

fn public_news_router() -> Router<AppState> {
    Router::new()
        .route("/getNewsList", get(get_news_list))
        .route("/getDetialNews", get(get_news_detail))
        .route("/getNewsImage", get(get_news_image))
        .route("/getNewsVideo", get(get_news_video))
}