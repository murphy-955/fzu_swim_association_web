use axum::Json;
use axum::extract::{Query, State};

use crate::app::AppState;
use crate::error::ApiError;

use super::admin_event::fetch_event_list;
use super::common::{ensure_game_exists, not_found};
use super::dto::{
    EventResultsParams, GameDetailParams, PublicGameListParams, TotalPointsParams,
};
use crate::api::common::FoulDescriptionMap;
use super::response::FunApiResponse;
use super::vo::{
    FunGameDetailVO, FunGameListVO, FunTotalPointsVO, PageVO, PublicEventResultItem,
    PublicEventResultRow, PublicEventResultsVO,
};

pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<PublicGameListParams>,
) -> Result<Json<FunApiResponse<PageVO<FunGameListVO>>>, ApiError<()>> {
    let page = params.page.unwrap_or(1).max(1);
    let size = params.size.unwrap_or(10).clamp(1, 100);

    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*) FROM fun_games
        WHERE is_deleted = 0
          AND status IN ('COMPETITION_IN_PROGRESS', 'COMPETITION_FINISHED', 'ONGOING', 'FINISHED', 'IN_PROGRESS')
        "#,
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
          AND status IN ('COMPETITION_IN_PROGRESS', 'COMPETITION_FINISHED', 'ONGOING', 'FINISHED', 'IN_PROGRESS')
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

pub async fn detail(
    State(state): State<AppState>,
    Query(params): Query<GameDetailParams>,
) -> Result<Json<FunApiResponse<FunGameDetailVO>>, ApiError<()>> {
    let game = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, String)>(
        r#"
        SELECT competition_id, game_name,
               DATE_FORMAT(start_time, '%Y-%m-%d %H:%i:%s') AS start_time,
               DATE_FORMAT(end_time, '%Y-%m-%d %H:%i:%s') AS end_time,
               status
        FROM fun_games
        WHERE competition_id = ? AND is_deleted = 0
        LIMIT 1
        "#,
    )
    .bind(&params.competition_id)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| not_found("趣味运动会活动不存在"))?;

    let events = fetch_event_list(&state.mysql_pool, &params.competition_id).await?;

    Ok(Json(FunApiResponse::success(FunGameDetailVO {
        competition_id: game.0,
        game_name: game.1,
        start_time: game.2,
        end_time: game.3,
        status: game.4,
        events,
    })))
}

pub async fn get_event_results(
    State(state): State<AppState>,
    Query(params): Query<EventResultsParams>,
) -> Result<Json<FunApiResponse<PublicEventResultsVO>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &params.competition_id).await?;

    let event = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT event_name, unit FROM fun_game_events WHERE id = ? AND competition_id = ?",
    )
    .bind(params.event_id)
    .bind(&params.competition_id)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| not_found("项目不存在或不属于该活动"))?;

    let round = match params.round {
        Some(r) => r,
        None => {
            let max_round = sqlx::query_scalar::<_, Option<i8>>(
                "SELECT MAX(round) FROM fun_game_results WHERE competition_id = ? AND event_id = ?",
            )
            .bind(&params.competition_id)
            .bind(params.event_id)
            .fetch_one(&state.mysql_pool)
            .await?;
            max_round.map(i32::from).unwrap_or(1)
        }
    };

    let rows = sqlx::query_as::<_, PublicEventResultRow>(
        r#"
        SELECT r.road, t.college, t.team_name,
               CAST(r.raw_score AS DOUBLE) AS raw_score,
               r.is_valid, r.invalid_type, r.ranking, r.points
        FROM fun_game_results r
        INNER JOIN fun_game_teams t ON r.team_id = t.id
        WHERE r.competition_id = ? AND r.event_id = ? AND r.round = ? AND r.is_locked = TRUE
        ORDER BY r.road ASC
        "#,
    )
    .bind(&params.competition_id)
    .bind(params.event_id)
    .bind(round as i8)
    .fetch_all(&state.mysql_pool)
    .await?;

    let results = rows
        .into_iter()
        .map(|r| {
            if r.is_valid {
                PublicEventResultItem {
                    road: r.road,
                    college: r.college,
                    team_name: r.team_name,
                    raw_score: r.raw_score,
                    ranking: r.ranking,
                    points: r.points.or(Some(0)),
                    display: None,
                }
            } else {
                let display = match r.invalid_type.as_deref() {
                    Some("ABSTAIN") => "弃权",
                    _ => "犯规",
                };
                PublicEventResultItem {
                    road: r.road,
                    college: r.college,
                    team_name: r.team_name,
                    raw_score: None,
                    ranking: None,
                    points: None,
                    display: Some(display.to_string()),
                }
            }
        })
        .collect();

    Ok(Json(FunApiResponse::success(PublicEventResultsVO {
        event_name: event.0,
        unit: event.1,
        results,
    })))
}

pub async fn get_total_points(
    State(state): State<AppState>,
    Query(params): Query<TotalPointsParams>,
) -> Result<Json<FunApiResponse<Vec<FunTotalPointsVO>>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &params.competition_id).await?;

    let list = sqlx::query_as::<_, FunTotalPointsVO>(
        r#"
        SELECT t.college AS college,
               MAX(t.team_name) AS team_name,
               CAST(COALESCE(SUM(r.points), 0) AS SIGNED) AS total_points
        FROM fun_game_results r
        INNER JOIN fun_game_teams t ON r.team_id = t.id
        INNER JOIN fun_game_events e ON r.event_id = e.id
        WHERE r.competition_id = ?
          AND r.is_locked = TRUE
          AND r.round = (
              SELECT MAX(r2.round) FROM fun_game_results r2 WHERE r2.event_id = r.event_id
          )
        GROUP BY t.college
        ORDER BY total_points DESC, t.college ASC
        "#,
    )
    .bind(&params.competition_id)
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(list)))
}

pub async fn foul_reason() -> Json<FunApiResponse<FoulDescriptionMap>> {
    Json(FunApiResponse::success(FoulDescriptionMap))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn foul_reason_returns_full_enum_map() {
        let foul_resp = foul_reason().await;
        let value = serde_json::to_value(&foul_resp.0).unwrap();
        assert_eq!(value["data"].as_object().unwrap().len(), 94);
        assert_eq!(value["data"]["FALSE_START"], "出发抢跳");
    }
}
