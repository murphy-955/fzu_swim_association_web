mod get_news_list;
mod router;
mod get_news_dteail;
mod get_news_image;
mod get_news_video;
mod news_detail;
mod news_content_type;

pub use router::api_v1_news_router;
pub(crate) use news_detail::NewsDetail;
pub(crate) use news_content_type::NewsContentType;