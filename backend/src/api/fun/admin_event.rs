use axum::Json;
use axum::extract::State;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{ensure_game_exists, not_found, unprocessable};
use super::dto::{
    CreateEventReq, DeleteEventReq, EventListReq, UpdateEventReq,
};
use super::response::FunApiResponse;
use super::vo::{EventIdVO, FunEventVO};

pub async fn fetch_event_list(
    pool: &sqlx::MySqlPool,
    competition_id: &str,
) -> Result<Vec<FunEventVO>, ApiError<()>> {
    let events = sqlx::query_as::<_, FunEventVO>(
        r#"
        SELECT id AS event_id, event_name, rules, unit,
               CAST(sort_direction AS SIGNED) AS sort_direction,
               COALESCE(sort_order, 0) AS sort_order
        FROM fun_game_events
        WHERE competition_id = ?
        ORDER BY sort_order ASC, id ASC
        "#,
    )
    .bind(competition_id)
    .fetch_all(pool)
    .await?;
    Ok(events)
}

pub async fn create_event(
    State(state): State<AppState>,
    Json(req): Json<CreateEventReq>,
) -> Result<Json<FunApiResponse<EventIdVO>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    let event_name = req.event_name.trim();
    if event_name.is_empty() || event_name.chars().count() > 255 {
        return Err(unprocessable("项目名称不能为空且长度不能超过 255 个字符"));
    }
    let sort_direction = req.sort_direction.unwrap_or(0);
    if sort_direction != 0 && sort_direction != 1 {
        return Err(unprocessable("sortDirection 只能为 0（升序）或 1（降序）"));
    }

    let result = sqlx::query(
        r#"
        INSERT INTO fun_game_events (competition_id, event_name, rules, unit, sort_direction, sort_order)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&req.competition_id)
    .bind(event_name)
    .bind(req.rules.as_deref())
    .bind(req.unit.as_deref())
    .bind(sort_direction as i8)
    .bind(req.sort_order.unwrap_or(0))
    .execute(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(EventIdVO {
        event_id: result.last_insert_id() as i64,
    })))
}

pub async fn update_event(
    State(state): State<AppState>,
    Json(req): Json<UpdateEventReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    let event_id = req.event_id.or(req.id).ok_or_else(|| {
        unprocessable("eventId 不能为空")
    })?;

    if let Some(ref name) = req.event_name {
        if name.trim().is_empty() {
            return Err(unprocessable("项目名称不能为空"));
        }
    }
    if let Some(dir) = req.sort_direction {
        if dir != 0 && dir != 1 {
            return Err(unprocessable("sortDirection 只能为 0（升序）或 1（降序）"));
        }
    }

    let result = sqlx::query(
        r#"
        UPDATE fun_game_events
        SET event_name = COALESCE(?, event_name),
            rules = COALESCE(?, rules),
            unit = COALESCE(?, unit),
            sort_direction = COALESCE(?, sort_direction),
            sort_order = COALESCE(?, sort_order)
        WHERE id = ? AND competition_id = ?
        "#,
    )
    .bind(req.event_name.as_deref().map(str::trim))
    .bind(req.rules.as_deref())
    .bind(req.unit.as_deref())
    .bind(req.sort_direction.map(|d| d as i8))
    .bind(req.sort_order)
    .bind(event_id)
    .bind(&req.competition_id)
    .execute(&state.mysql_pool)
    .await?;

    if result.rows_affected() == 0 {
        let exists = sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM fun_game_events WHERE id = ? AND competition_id = ?",
        )
        .bind(event_id)
        .bind(&req.competition_id)
        .fetch_optional(&state.mysql_pool)
        .await?;
        if exists.is_none() {
            return Err(not_found("项目不存在或不属于该活动"));
        }
    }

    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn delete_event(
    State(state): State<AppState>,
    Json(req): Json<DeleteEventReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let mut tx = state.mysql_pool.begin().await?;

    sqlx::query("DELETE FROM fun_game_results WHERE event_id = ?")
        .bind(req.event_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        r#"
        DELETE m FROM fun_game_team_members m
        INNER JOIN fun_game_teams t ON m.team_id = t.id
        WHERE t.event_id = ?
        "#,
    )
    .bind(req.event_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM fun_game_teams WHERE event_id = ?")
        .bind(req.event_id)
        .execute(&mut *tx)
        .await?;

    let result = sqlx::query("DELETE FROM fun_game_events WHERE id = ?")
        .bind(req.event_id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(not_found("项目不存在"));
    }

    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn get_event_list(
    State(state): State<AppState>,
    Json(req): Json<EventListReq>,
) -> Result<Json<FunApiResponse<Vec<FunEventVO>>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    let events = fetch_event_list(&state.mysql_pool, &req.competition_id).await?;
    Ok(Json(FunApiResponse::success(events)))
}
