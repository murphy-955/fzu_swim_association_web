use crate::api::business_code::BusinessCode;
use crate::api::news::{NewsContentType, NewsDetail};
use crate::api::response::ApiResponse;
use crate::app::AppState;
use crate::token::token::{TokenType, check, decode};
use crate::error::ApiError;
use axum::Json;
use axum::extract::State;
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

static NEWS_IMG_RE: LazyLock<Regex> = LazyLock::new(|| {
    // uuid 是 32 位十六进制，type=webp 固定
    Regex::new(r"^/api/v1/news/getNewsImage\?uuid=[0-9a-f]{32}&type=webp$").unwrap()
});

/// # 管理员发布新闻 `/api/v1/admin/publishNews`
///
/// 详情见[6.2 管理员发布新闻](https://github.com/murphy-955/fzu_swim_association_web/blob/main/docs/03-%E6%8E%A5%E5%8F%A3/%E6%8E%A5%E5%8F%A3%E6%96%87%E6%A1%A3.md#62-%E7%AE%A1%E7%90%86%E5%91%98%E5%8F%91%E5%B8%83%E6%96%B0%E9%97%BB)
///
/// # 鉴权与正文校验
/// - `token`：校验 JWT 签名与有效期，且 `token_type` 必须为 `AdminAccess`，并与 Redis 中保存的 access jti 一致
/// - `title`：去除首尾空白后非空且不超过 255 个字符（对应 `news.title VARCHAR(255)`），做敏感词与尖括号检查
/// - 常规模式：`content` 非空，`text` / `image` / `video` 块按顺序混排，视频块最多 1 个，文本与标题一样做敏感词和 XSS 字符检查
/// - 公众号模式：`content` 长度必须为 1 且为合法 `wechat_official_account` 块（22 位字母或数字 token），不与其他块混排
///
/// # 入库说明（`news` 表）
/// - `title`：写入去除首尾空白后的标题
/// - `content`：内容块数组序列化为 JSON 写入 JSON 列，字段与详情接口返回的 `NewsDetail` 一致
/// - `type`：新闻分类列（`VARCHAR(20) NOT NULL`），统一写入 `"news"`，不能写 22 字符的 `"wechat_official_account"`
/// - `view`、`deleted`：省略不写，使用表默认值 `0` 和 `false`
/// - `publish_time`：写入数据库当前时间 `NOW()`
///
/// # 返回值
/// - 成功：HTTP 200，`data` 为只包含新新闻自增 `id` 的单元素数组（如 `[123]`）
/// - Token 无效：业务状态码 `TokenError`（425）
/// - 参数或正文校验失败：业务状态码 `BadRequest`（400）或 `UnprocessableEntity`（422），`message` 附具体原因
/// - 敏感词或 XSS 字符命中：业务状态码 `IncludeSensitiveContent`（451）
/// - MySQL 写入失败：HTTP 500（`InternalServerError`）
pub async fn publish_news(
    State(state): State<AppState>,
    Json(request): Json<PublishNewsRequest>,
) -> Result<Json<ApiResponse<i64>>, ApiError<()>> {
    check_news(&request, &state).await?;

    let content = serde_json::to_value(&request.content).map_err(|error| {
        tracing::error!(error = ?error, "新闻正文 JSON 序列化失败");
        ApiError::internal()
    })?;

    let result = sqlx::query(
        r#"
        INSERT INTO news (title, content, type, publish_time)
        VALUES (?, ?, ?, NOW())
        "#,
    )
    .bind(request.title.trim())
    .bind(content)
    .bind("news")
    .execute(&state.mysql_pool)
    .await?;

    Ok(Json(ApiResponse::success(vec![
        result.last_insert_id() as i64
    ])))
}

async fn check_news(request: &PublishNewsRequest, state: &AppState) -> Result<(), ApiError<()>> {
    let Some(token) = decode(&request.token, &state.jwt_secret) else {
        return Err(ApiError::new(BusinessCode::TokenError, vec![]));
    };
    if token.token_type != TokenType::AdminAccess
        || !check(&token, &state.redis_client, TokenType::AdminAccess).await
    {
        return Err(ApiError::new(BusinessCode::TokenError, vec![]));
    }

    let title = request.title.trim();
    if title.is_empty() || title.chars().count() > 255 {
        return Err(unprocessable("标题不能为空且长度不能超过 255 个字符"));
    }
    if let Some(word) = state.sensitive_filter.find_first(title) {
        return Err(sensitive(format!("标题包含敏感内容`{word}`")));
    }
    if let Some(ch) = title.chars().find(|&c| c == '<' || c == '>') {
        return Err(sensitive(format!(
            "标题包含非法符号 `{ch}`，为防止 XSS 攻击，标题中不允许输入尖括号 < >"
        )));
    }

    let content = &request.content;
    if content.is_empty() {
        return Err(ApiError::new(BusinessCode::BadRequest, vec![]));
    }

    // 处理微信公众号的情况：必须单独成篇且 token 合法
    if content[0].news_type == NewsContentType::WechatOfficialAccount {
        if content.len() == 1 && content[0].check_wechat_official_account() {
            return Ok(());
        }
        return Err(unprocessable(
            "微信公众号文章必须单独成篇，且 data 为 22 位字母或数字 token",
        ));
    }

    let mut video_count = 0;
    for news in content {
        match news.news_type {
            NewsContentType::Text => {
                // data 不能为空或全为空白
                let data = match &news.data {
                    Some(v) if !v.trim().is_empty() => v,
                    _ => return Err(unprocessable("文本块的 data 不能为空")),
                };
                // url 在 text 必须为空
                if news.url.is_some() {
                    return Err(unprocessable("文本块不允许携带 url"));
                }
                // 是否包含敏感词
                if let Some(word) = news.check_text(state.sensitive_filter.clone()) {
                    return Err(sensitive(format!("正文包含敏感内容`{word}`")));
                }
                // 是否包含非法符号，以防止XSS
                if let Some(ch) = data.chars().find(|&c| c == '<' || c == '>') {
                    return Err(sensitive(format!(
                        "正文包含非法符号 `{ch}`，为防止 XSS 攻击，文本中不允许输入 HTML 标签或尖括号 < >"
                    )));
                }
            }
            NewsContentType::Image => {
                if news.data.is_some() {
                    return Err(unprocessable("图片块不允许携带 data"));
                }
                let Some(url) = news.url.as_deref() else {
                    return Err(unprocessable("图片块缺少 url"));
                };
                if !NEWS_IMG_RE.is_match(url) {
                    return Err(unprocessable("图片块 url 格式不正确"));
                }
                // preview 为可选的图片说明文字，无需额外校验
            }
            NewsContentType::Video => {
                video_count += 1;
                if video_count > 1 {
                    return Err(unprocessable("一篇新闻最多包含 1 个视频块"));
                }
                if news.data.is_some() {
                    return Err(unprocessable("视频块不允许携带 data"));
                }
                if news.url.as_deref().is_none_or(|url| url.trim().is_empty()) {
                    return Err(unprocessable("视频块缺少 url"));
                }
                // preview 为可选的封面图 URL，允许为空
            }
            NewsContentType::WechatOfficialAccount => {
                return Err(unprocessable("微信公众号块不能与其他内容块混排"));
            }
        }
    }

    Ok(())
}

fn unprocessable(message: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::UnprocessableEntity, vec![]);
    err.message = message.into();
    err
}

fn sensitive(message: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::IncludeSensitiveContent, vec![]);
    err.message = message.into();
    err
}

#[derive(Deserialize)]
pub struct PublishNewsRequest {
    token: String,
    title: String,
    content: Vec<NewsDetail>,
}
