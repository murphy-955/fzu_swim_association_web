use axum::Json;
use axum::extract::State;
use sqlx::FromRow;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{not_found, unprocessable};
use super::dto::{GetResultsReq, UpdateResultReq};
use super::ranking::recalc_in_tx;
use super::response::FunApiResponse;
use super::vo::FunResultVO;

#[derive(FromRow)]
struct ResultDetail {
    event_id: i64,
    round: i8,
    raw_score: Option<f64>,
    is_valid: bool,
    invalid_type: Option<String>,
    invalid_reason: Option<String>,
}

pub async fn get_results(
    State(state): State<AppState>,
    Json(req): Json<GetResultsReq>,
) -> Result<Json<FunApiResponse<Vec<FunResultVO>>>, ApiError<()>> {
    let list = sqlx::query_as::<_, FunResultVO>(
        r#"
        SELECT r.id AS result_id, r.road, t.college, t.team_name,
               CAST(r.raw_score AS DOUBLE) AS raw_score,
               r.is_valid, r.invalid_type, r.invalid_reason,
               r.ranking, COALESCE(r.points, 0) AS points, r.is_locked,
               CAST(r.round AS SIGNED) AS round
        FROM fun_game_results r
        INNER JOIN fun_game_teams t ON r.team_id = t.id
        WHERE r.event_id = ?
        ORDER BY CAST(r.round AS SIGNED) ASC, r.road ASC
        "#,
    )
    .bind(req.event_id)
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(list)))
}

pub async fn update_result(
    State(state): State<AppState>,
    Json(req): Json<UpdateResultReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let row = sqlx::query_as::<_, ResultDetail>(
        r#"
        SELECT event_id, round,
               CAST(raw_score AS DOUBLE) AS raw_score, is_valid,
               invalid_type, invalid_reason
        FROM fun_game_results
        WHERE id = ?
        "#,
    )
    .bind(req.result_id)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| not_found("成绩记录不存在"))?;

    let round = i32::from(row.round);
    let new_raw_score = req.raw_score.or(row.raw_score);
    let new_is_valid = req.is_valid.unwrap_or(row.is_valid);
    let new_invalid_type = if new_is_valid {
        None
    } else {
        req.invalid_type.or(row.invalid_type)
    };
    let new_invalid_reason = if new_is_valid {
        None
    } else {
        req.invalid_reason.or(row.invalid_reason)
    };

    if !new_is_valid {
        if new_invalid_type.as_deref().is_none_or(|s| s.trim().is_empty()) {
            return Err(unprocessable("isValid 为 false 时 invalidType 必填"));
        }
        if new_invalid_reason.as_deref().is_none_or(|s| s.trim().is_empty()) {
            return Err(unprocessable("isValid 为 false 时 invalidReason 必填"));
        }
    }
    if new_is_valid && new_raw_score.is_none() {
        return Err(unprocessable("有效成绩必须提供 rawScore"));
    }

    let mut tx = state.mysql_pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE fun_game_results
        SET raw_score = ?, is_valid = ?, invalid_type = ?, invalid_reason = ?,
            is_locked = COALESCE(?, is_locked)
        WHERE id = ?
        "#,
    )
    .bind(new_raw_score)
    .bind(new_is_valid)
    .bind(&new_invalid_type)
    .bind(&new_invalid_reason)
    .bind(req.is_locked)
    .bind(req.result_id)
    .execute(&mut *tx)
    .await?;

    recalc_in_tx(&mut tx, row.event_id, round).await?;
    tx.commit().await?;

    Ok(Json(FunApiResponse::success_empty()))
}
