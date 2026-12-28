use std::collections::HashSet;

use axum::Json;
use axum::extract::State;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{is_unique_violation, not_found, unprocessable};
use super::dto::{AssignRoadReq, TeamRoadItem};
use super::response::FunApiResponse;

struct ValidatedRoads {
    competition_id: String,
    items: Vec<(i64, i32, i32)>,
}

async fn validate_team_roads(
    pool: &sqlx::MySqlPool,
    event_id: i64,
    team_roads: &[TeamRoadItem],
) -> Result<ValidatedRoads, ApiError<()>> {
    if team_roads.is_empty() {
        return Err(unprocessable("teamRoads 不能为空"));
    }

    let competition_id = sqlx::query_scalar::<_, String>(
        "SELECT competition_id FROM fun_game_events WHERE id = ?",
    )
    .bind(event_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found("项目不存在"))?;

    let mut seen_slots = HashSet::new();
    let mut seen_teams = HashSet::new();
    let mut items = Vec::with_capacity(team_roads.len());

    for tr in team_roads {
        if !(1..=8).contains(&tr.road) {
            return Err(unprocessable("道次 road 必须在 1-8 之间"));
        }
        let round = tr.round.unwrap_or(1);
        if round < 1 || round > 127 {
            return Err(unprocessable("轮次 round 必须在 1-127 之间"));
        }
        if !seen_slots.insert((round, tr.road)) {
            return Err(unprocessable(format!(
                "第 {round} 轮道次 {} 重复分配",
                tr.road
            )));
        }
        if !seen_teams.insert((round, tr.team_id)) {
            return Err(unprocessable("同一队伍在同一轮次中被重复分配道次"));
        }

        let belongs = sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM fun_game_teams WHERE id = ? AND event_id = ?",
        )
        .bind(tr.team_id)
        .bind(event_id)
        .fetch_optional(pool)
        .await?;
        if belongs.is_none() {
            return Err(unprocessable(format!("队伍 {} 不属于该项目", tr.team_id)));
        }

        items.push((tr.team_id, tr.road, round));
    }

    Ok(ValidatedRoads {
        competition_id,
        items,
    })
}

pub async fn assign_road(
    State(state): State<AppState>,
    Json(req): Json<AssignRoadReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let validated = validate_team_roads(&state.mysql_pool, req.event_id, &req.team_roads).await?;
    let mut tx = state.mysql_pool.begin().await?;

    for (team_id, road, round) in &validated.items {
        sqlx::query("UPDATE fun_game_teams SET road = ?, round = ? WHERE id = ? AND event_id = ?")
            .bind(road)
            .bind(round)
            .bind(team_id)
            .bind(req.event_id)
            .execute(&mut *tx)
            .await?;

        let existing_result = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM fun_game_results WHERE event_id = ? AND team_id = ? AND round = ? LIMIT 1",
        )
        .bind(req.event_id)
        .bind(team_id)
        .bind(round)
        .fetch_optional(&mut *tx)
        .await?;

        let op_res = if let Some(result_id) = existing_result {
            sqlx::query("UPDATE fun_game_results SET road = ? WHERE id = ?")
                .bind(road)
                .bind(result_id)
                .execute(&mut *tx)
                .await
        } else {
            sqlx::query(
                r#"
                INSERT INTO fun_game_results
                    (competition_id, event_id, team_id, road, round, is_valid, points, is_locked)
                VALUES (?, ?, ?, ?, ?, TRUE, 0, FALSE)
                "#,
            )
            .bind(&validated.competition_id)
            .bind(req.event_id)
            .bind(team_id)
            .bind(road)
            .bind(round)
            .execute(&mut *tx)
            .await
        };

        if let Err(e) = op_res {
            if is_unique_violation(&e) {
                return Err(unprocessable(format!(
                    "第 {round} 轮道次 {road} 已被其他队伍占用"
                )));
            }
            return Err(e.into());
        }
    }

    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn update_road(
    State(state): State<AppState>,
    Json(req): Json<AssignRoadReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let validated = validate_team_roads(&state.mysql_pool, req.event_id, &req.team_roads).await?;
    let mut tx = state.mysql_pool.begin().await?;

    for (team_id, _, round) in &validated.items {
        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM fun_game_results WHERE team_id = ? AND event_id = ? AND round = ? LIMIT 1",
        )
        .bind(team_id)
        .bind(req.event_id)
        .bind(round)
        .fetch_optional(&mut *tx)
        .await?;
        if exists.is_none() {
            return Err(not_found(format!(
                "队伍 {team_id} 在第 {round} 轮的成绩记录不存在，无法更新道次"
            )));
        }
    }

    let update_result = async {
        for (team_id, road, round) in &validated.items {
            sqlx::query(
                "UPDATE fun_game_results SET road = -? WHERE team_id = ? AND event_id = ? AND round = ?",
            )
            .bind(road)
            .bind(team_id)
            .bind(req.event_id)
            .bind(round)
            .execute(&mut *tx)
            .await?;
        }
        for (team_id, road, round) in &validated.items {
            sqlx::query(
                "UPDATE fun_game_results SET road = ? WHERE team_id = ? AND event_id = ? AND round = ?",
            )
            .bind(road)
            .bind(team_id)
            .bind(req.event_id)
            .bind(round)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE fun_game_teams SET road = ?, round = ? WHERE id = ? AND event_id = ?")
                .bind(road)
                .bind(round)
                .bind(team_id)
                .bind(req.event_id)
                .execute(&mut *tx)
                .await?;
        }
        Ok::<(), sqlx::Error>(())
    }
    .await;

    if let Err(e) = update_result {
        if is_unique_violation(&e) {
            return Err(unprocessable("目标道次已被同轮次其他队伍占用，已回滚"));
        }
        return Err(e.into());
    }

    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}
