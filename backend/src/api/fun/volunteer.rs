use axum::extract::{Extension, Query, State};
use axum::Json;
use sqlx::FromRow;

use crate::api::business_code::BusinessCode;
use crate::app::AppState;
use crate::enm::FzuCollegeEnm;
use crate::error::ApiError;
use crate::token::token::Claims;

use super::auth::{generate_fun_volunteer_token, save_fun_volunteer_jti};
use super::common::{not_found, road_allowed, unprocessable};
use super::dto::{
    ConfirmResultsReq, QueryCompetitionParams, ReviewResultsReq, UploadResultReq,
    VolunteerEventListReq, VolunteerLoginReq,
};
use super::ranking::{compute_ranking, ScoreRow};
use super::response::FunApiResponse;
use super::vo::{
    CompetitionBriefVO, FunReviewResultVO, FunVolunteerEventVO, FunVolunteerLoginVO,
};
use std::collections::HashMap;

#[derive(FromRow)]
struct VolunteerIdentity {
    competition_id: String,
    position: String,
    road: i8,
}

async fn load_volunteer(
    state: &AppState,
    claims: &Claims,
) -> Result<VolunteerIdentity, ApiError<()>> {
    let volunteer_id = claims
        .sub
        .parse::<i64>()
        .map_err(|_| ApiError::new(BusinessCode::TokenError, vec![]))?;
    let row = sqlx::query_as::<_, (String, String, i8)>(
        "SELECT competition_id, position, road FROM fun_game_volunteers WHERE id = ?",
    )
    .bind(volunteer_id)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| ApiError::new(BusinessCode::TokenError, vec![]))?;
    Ok(VolunteerIdentity {
        competition_id: row.0,
        position: row.1,
        road: row.2,
    })
}

async fn ensure_event_in_competition(
    state: &AppState,
    event_id: i64,
    competition_id: &str,
) -> Result<i32, ApiError<()>> {
    let row = sqlx::query_as::<_, (String, i8)>(
        "SELECT competition_id, sort_direction FROM fun_game_events WHERE id = ?",
    )
    .bind(event_id)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| not_found("项目不存在"))?;
    if row.0 != competition_id {
        return Err(unprocessable("项目不属于当前志愿者所在的活动"));
    }
    Ok(i32::from(row.1))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<VolunteerLoginReq>,
) -> Result<Json<FunApiResponse<FunVolunteerLoginVO>>, ApiError<()>> {
    let row = sqlx::query_as::<_, (i64, String, i8)>(
        r#"
        SELECT v.id, v.position, v.road
        FROM fun_game_volunteers v
        INNER JOIN fun_games g ON v.competition_id = g.competition_id
        WHERE v.competition_id = ? AND v.name = ? AND v.student_number = ?
          AND v.password = ? AND g.is_deleted = 0
        LIMIT 1
        "#,
    )
    .bind(&req.competition_id)
    .bind(req.name.trim())
    .bind(req.student_number.trim())
    .bind(req.password.trim())
    .fetch_optional(&state.mysql_pool)
    .await?;

    let Some((volunteer_id, position, db_road)) = row else {
        let mut err = ApiError::new(BusinessCode::LoginFailed, vec![]);
        err.message = "登录失败：学号、姓名、密码或活动不匹配".to_string();
        return Err(err);
    };

    let (token, jti) = generate_fun_volunteer_token(volunteer_id, &state.jwt_secret)?;
    save_fun_volunteer_jti(&state, volunteer_id, &jti).await?;

    let roads = super::common::db_to_roads(db_road);
    Ok(Json(FunApiResponse::success(FunVolunteerLoginVO {
        token,
        position,
        name: req.name.trim().to_string(),
        road: roads.first().copied(),
        roads,
    })))
}

pub async fn query_competition(
    State(state): State<AppState>,
    Query(params): Query<QueryCompetitionParams>,
) -> Result<Json<FunApiResponse<Vec<CompetitionBriefVO>>>, ApiError<()>> {
    let list = sqlx::query_as::<_, CompetitionBriefVO>(
        r#"
        SELECT g.competition_id AS id, g.game_name AS competition_name
        FROM fun_game_volunteers v
        INNER JOIN fun_games g ON v.competition_id = g.competition_id
        WHERE v.student_number = ? AND g.is_deleted = 0
        GROUP BY g.competition_id, g.game_name, g.id
        ORDER BY g.id DESC
        "#,
    )
    .bind(params.student_number.trim())
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(list)))
}

pub async fn get_event_list(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<VolunteerEventListReq>,
) -> Result<Json<FunApiResponse<Vec<FunVolunteerEventVO>>>, ApiError<()>> {
    let vol = load_volunteer(&state, &claims).await?;
    if vol.competition_id != req.competition_id {
        return Err(unprocessable("活动与当前志愿者令牌不匹配"));
    }

    let list = sqlx::query_as::<_, FunVolunteerEventVO>(
        r#"
        SELECT e.id AS event_id, e.event_name, e.unit,
               CAST(t.round AS SIGNED) AS round
        FROM fun_game_events e
        INNER JOIN (
            SELECT event_id, round FROM fun_game_results WHERE competition_id = ?
            UNION
            SELECT event_id, round FROM fun_game_teams WHERE competition_id = ?
        ) t ON t.event_id = e.id
        WHERE e.competition_id = ?
          AND (? IS NULL OR t.round = ?)
        ORDER BY e.sort_order ASC, e.id ASC, CAST(t.round AS SIGNED) ASC
        "#,
    )
    .bind(&req.competition_id)
    .bind(&req.competition_id)
    .bind(&req.competition_id)
    .bind(req.round)
    .bind(req.round)
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(list)))
}

pub async fn upload_result(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<UploadResultReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let vol = load_volunteer(&state, &claims).await?;
    if vol.position != "TIMER" {
        return Err(unprocessable("仅录入员（TIMER）可录入成绩"));
    }
    if !road_allowed(vol.road, req.road) {
        return Err(unprocessable("该志愿者无权管理此道次"));
    }

    ensure_event_in_competition(&state, req.event_id, &vol.competition_id).await?;
    let round = req.round.unwrap_or(1);
    let is_valid = req.is_valid.unwrap_or(true);

    let (invalid_type, invalid_reason) = if is_valid {
        if req.raw_score.is_none() {
            return Err(unprocessable("有效成绩必须填写 rawScore"));
        }
        (None, None)
    } else {
        let it = req
            .invalid_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| unprocessable("isValid 为 false 时 invalidType 必填"))?;
        let ir = req
            .invalid_reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| unprocessable("isValid 为 false 时 invalidReason 必填"))?;
        (Some(it.to_string()), Some(ir.to_string()))
    };

    let existing = sqlx::query_as::<_, (i64, bool)>(
        "SELECT id, is_locked FROM fun_game_results WHERE event_id = ? AND road = ? AND round = ? LIMIT 1",
    )
    .bind(req.event_id)
    .bind(req.road)
    .bind(round)
    .fetch_optional(&state.mysql_pool)
    .await?
    .ok_or_else(|| not_found("该道次成绩记录不存在，请先分配道次"))?;

    if existing.1 {
        return Err(unprocessable("成绩已锁定，志愿者不可再修改"));
    }

    sqlx::query(
        r#"
        UPDATE fun_game_results
        SET raw_score = ?, is_valid = ?, invalid_type = ?, invalid_reason = ?
        WHERE id = ? AND is_locked = FALSE
        "#,
    )
    .bind(req.raw_score)
    .bind(is_valid)
    .bind(invalid_type)
    .bind(invalid_reason)
    .bind(existing.0)
    .execute(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success_empty()))
}

#[derive(FromRow)]
struct ReviewRow {
    id: i64,
    road: i32,
    college: FzuCollegeEnm,
    team_name: Option<String>,
    raw_score: Option<f64>,
    is_valid: bool,
    invalid_type: Option<String>,
    invalid_reason: Option<String>,
}

pub async fn review_results(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<ReviewResultsReq>,
) -> Result<Json<FunApiResponse<Vec<FunReviewResultVO>>>, ApiError<()>> {
    let vol = load_volunteer(&state, &claims).await?;
    if vol.position != "EXECUTIVE_PRESIDENT" {
        return Err(unprocessable("仅执行总裁/审核员（EXECUTIVE_PRESIDENT）可审核成绩"));
    }
    let sort_direction =
        ensure_event_in_competition(&state, req.event_id, &vol.competition_id).await?;
    let round = req.round.unwrap_or(1);

    let rows = sqlx::query_as::<_, ReviewRow>(
        r#"
        SELECT r.id, r.road, t.college, t.team_name,
               CAST(r.raw_score AS DOUBLE) AS raw_score,
               r.is_valid, r.invalid_type, r.invalid_reason
        FROM fun_game_results r
        INNER JOIN fun_game_teams t ON r.team_id = t.id
        WHERE r.event_id = ? AND r.round = ?
        ORDER BY r.road ASC
        "#,
    )
    .bind(req.event_id)
    .bind(round)
    .fetch_all(&state.mysql_pool)
    .await?;

    let score_rows: Vec<ScoreRow> = rows
        .iter()
        .map(|r| ScoreRow {
            id: r.id,
            raw_score: r.raw_score,
            is_valid: r.is_valid,
        })
        .collect();
    let ranking_map: HashMap<i64, (Option<i32>, i32)> = compute_ranking(&score_rows, sort_direction)
        .into_iter()
        .map(|(id, ranking, points)| (id, (ranking, points)))
        .collect();

    let result = rows
        .into_iter()
        .map(|r| {
            let (temp_ranking, temp_points) =
                ranking_map.get(&r.id).copied().unwrap_or((None, 0));
            FunReviewResultVO {
                road: r.road,
                college: r.college,
                team_name: r.team_name,
                raw_score: r.raw_score,
                is_valid: r.is_valid,
                invalid_type: r.invalid_type,
                invalid_reason: r.invalid_reason,
                temp_ranking,
                temp_points,
            }
        })
        .collect();

    Ok(Json(FunApiResponse::success(result)))
}

pub async fn confirm_results(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<ConfirmResultsReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let vol = load_volunteer(&state, &claims).await?;
    if vol.position != "EXECUTIVE_PRESIDENT" {
        return Err(unprocessable("仅执行总裁/审核员（EXECUTIVE_PRESIDENT）可确认成绩"));
    }
    let sort_direction =
        ensure_event_in_competition(&state, req.event_id, &vol.competition_id).await?;
    let round = req.round.unwrap_or(1);

    let mut tx = state.mysql_pool.begin().await?;

    let rows = sqlx::query_as::<_, ScoreRow>(
        "SELECT id, CAST(raw_score AS DOUBLE) AS raw_score, is_valid FROM fun_game_results WHERE event_id = ? AND round = ? FOR UPDATE",
    )
    .bind(req.event_id)
    .bind(round)
    .fetch_all(&mut *tx)
    .await?;

    if rows.is_empty() {
        return Err(unprocessable("当前项目该轮次没有可确认的成绩记录"));
    }
    if rows.iter().any(|r| r.is_valid && r.raw_score.is_none()) {
        return Err(unprocessable("存在未录入成绩的有效道次，请确认所有道次均已录入成绩或标记为无效"));
    }

    for (id, ranking, points) in compute_ranking(&rows, sort_direction) {
        sqlx::query(
            "UPDATE fun_game_results SET ranking = ?, points = ?, is_locked = TRUE WHERE id = ?",
        )
        .bind(ranking)
        .bind(points)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}
