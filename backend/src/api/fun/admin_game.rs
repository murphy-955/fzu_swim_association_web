use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{bad_request, ensure_game_exists, normalize_datetime, unprocessable};
use super::dto::{
    CreateGameReq, DeleteGameReq, GameListReq, UpdateGameReq,
};
use super::response::FunApiResponse;
use super::vo::{CompetitionIdVO, FunGameListVO, PageVO};

pub async fn create_game(
    State(state): State<AppState>,
    Json(req): Json<CreateGameReq>,
) -> Result<Json<FunApiResponse<CompetitionIdVO>>, ApiError<()>> {
    let game_name = req.game_name.trim();
    if game_name.is_empty() || game_name.chars().count() > 255 {
        return Err(unprocessable("活动名称不能为空且长度不能超过 255 个字符"));
    }
    let start_time = normalize_datetime(&req.start_time)?;
    let end_time = normalize_datetime(&req.end_time)?;
    if start_time > end_time {
        return Err(bad_request("活动开始时间不能晚于结束时间"));
    }
    let status = req
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("REGISTRATION_IN");
    let competition_id = Uuid::new_v4().simple().to_string();

    sqlx::query(
        r#"
        INSERT INTO fun_games (competition_id, game_name, start_time, end_time, status, is_deleted)
        VALUES (?, ?, ?, ?, ?, 0)
        "#,
    )
    .bind(&competition_id)
    .bind(game_name)
    .bind(&start_time)
    .bind(&end_time)
    .bind(status)
    .execute(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(CompetitionIdVO {
        competition_id,
    })))
}

pub async fn update_game(
    State(state): State<AppState>,
    Json(req): Json<UpdateGameReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;

    if let Some(ref name) = req.game_name {
        if name.trim().is_empty() || name.trim().chars().count() > 255 {
            return Err(unprocessable("活动名称不能为空且长度不能超过 255 个字符"));
        }
    }

    let start_time = match req.start_time.as_deref() {
        Some(s) => Some(normalize_datetime(s)?),
        None => None,
    };
    let end_time = match req.end_time.as_deref() {
        Some(s) => Some(normalize_datetime(s)?),
        None => None,
    };

    let result = sqlx::query(
        r#"
        UPDATE fun_games
        SET game_name = COALESCE(?, game_name),
            start_time = COALESCE(?, start_time),
            end_time = COALESCE(?, end_time),
            status = COALESCE(?, status)
        WHERE competition_id = ? AND is_deleted = 0
        "#,
    )
    .bind(req.game_name.as_deref().map(str::trim))
    .bind(start_time)
    .bind(end_time)
    .bind(req.status.as_deref().map(str::trim))
    .bind(&req.competition_id)
    .execute(&state.mysql_pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(bad_request("活动不存在或已被删除"));
    }

    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn delete_game(
    State(state): State<AppState>,
    Json(req): Json<DeleteGameReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let result = sqlx::query(
        "UPDATE fun_games SET is_deleted = 1 WHERE competition_id = ? AND is_deleted = 0",
    )
    .bind(&req.competition_id)
    .execute(&state.mysql_pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(crate::api::fun::common::not_found("趣味运动会活动不存在"));
    }

    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn get_game_list(
    State(state): State<AppState>,
    Json(req): Json<GameListReq>,
) -> Result<Json<FunApiResponse<PageVO<FunGameListVO>>>, ApiError<()>> {
    let page = req.page.unwrap_or(1).max(1);
    let size = req.size.unwrap_or(10).clamp(1, 1000);

    let total = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM fun_games WHERE is_deleted = 0",
    )
    .fetch_one(&state.mysql_pool)
    .await?;

    let list = sqlx::query_as::<_, FunGameListVO>(
        r#"
        SELECT competition_id, game_name,
               DATE_FORMAT(start_time, '%Y-%m-%d %H:%i:%s') AS start_time,
               DATE_FORMAT(end_time, '%Y-%m-%d %H:%i:%s') AS end_time,
               status
        FROM fun_games
        WHERE is_deleted = 0
        ORDER BY start_time DESC, id DESC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(size)
    .bind((page - 1) * size)
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(PageVO { list, total })))
}
