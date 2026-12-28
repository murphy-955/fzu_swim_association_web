use axum::Json;
use axum::extract::State;
use sqlx::FromRow;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{
    ensure_game_exists, is_unique_violation, normalize_team_name, not_found, unprocessable,
};
use super::dto::{
    CreateTeamReq, DeleteTeamReq, MemberInput, TeamListReq, UpdateTeamReq,
};
use super::response::FunApiResponse;
use super::vo::{FunMemberVO, FunTeamVO, TeamIdVO};

#[derive(FromRow)]
struct TeamRow {
    team_id: i64,
    college: String,
    team_name: Option<String>,
    road: Option<i32>,
}

fn validate_members(college: &str, members: &[MemberInput]) -> Result<(), ApiError<()>> {
    if members.is_empty() {
        return Err(unprocessable("队员列表不能为空"));
    }
    for m in members {
        if m.name.trim().is_empty() || m.student_number.trim().is_empty() {
            return Err(unprocessable("队员姓名和学号不能为空"));
        }
        if m.college.trim() != college.trim() {
            return Err(unprocessable(format!(
                "队员 {} 的学院与报名学院不一致",
                m.name
            )));
        }
    }
    Ok(())
}

async fn insert_members(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    team_id: i64,
    members: &[MemberInput],
) -> Result<(), ApiError<()>> {
    for m in members {
        sqlx::query(
            "INSERT INTO fun_game_team_members (team_id, name, student_number, college) VALUES (?, ?, ?, ?)",
        )
        .bind(team_id)
        .bind(m.name.trim())
        .bind(m.student_number.trim())
        .bind(m.college.trim())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub async fn create_team(
    State(state): State<AppState>,
    Json(req): Json<CreateTeamReq>,
) -> Result<Json<FunApiResponse<TeamIdVO>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    let college = req.college.trim();
    if college.is_empty() {
        return Err(unprocessable("报名学院不能为空"));
    }
    validate_members(college, &req.members)?;

    let event_comp = sqlx::query_scalar::<_, String>(
        "SELECT competition_id FROM fun_game_events WHERE id = ?",
    )
    .bind(req.event_id)
    .fetch_optional(&state.mysql_pool)
    .await?;
    if event_comp.as_deref() != Some(req.competition_id.as_str()) {
        return Err(unprocessable("项目不存在或不属于该活动"));
    }

    let mut tx = state.mysql_pool.begin().await?;
    let insert_res = sqlx::query(
        r#"
        INSERT INTO fun_game_teams (competition_id, event_id, college, team_name, round)
        VALUES (?, ?, ?, ?, 1)
        "#,
    )
    .bind(&req.competition_id)
    .bind(req.event_id)
    .bind(college)
    .bind(normalize_team_name(req.team_name))
    .execute(&mut *tx)
    .await;

    let result = match insert_res {
        Ok(r) => r,
        Err(e) if is_unique_violation(&e) => {
            return Err(unprocessable("该学院在此项目下已报名参赛队伍"));
        }
        Err(e) => return Err(e.into()),
    };
    let team_id = result.last_insert_id() as i64;
    insert_members(&mut tx, team_id, &req.members).await?;
    tx.commit().await?;

    Ok(Json(FunApiResponse::success(TeamIdVO { team_id })))
}

pub async fn update_team(
    State(state): State<AppState>,
    Json(req): Json<UpdateTeamReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let mut tx = state.mysql_pool.begin().await?;

    let existing = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT college, team_name FROM fun_game_teams WHERE id = ?",
    )
    .bind(req.team_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((old_college, old_team_name)) = existing else {
        return Err(not_found("参赛队伍不存在"));
    };

    let new_college = req
        .college
        .as_deref()
        .map(str::trim)
        .unwrap_or(&old_college);
    if new_college.is_empty() {
        return Err(unprocessable("报名学院不能为空"));
    }
    let new_team_name = if req.team_name.is_some() {
        normalize_team_name(req.team_name)
    } else {
        old_team_name
    };

    if let Some(members) = &req.members {
        validate_members(new_college, members)?;
    }

    let update_res = sqlx::query(
        r#"
        UPDATE fun_game_teams
        SET college = ?, team_name = ?
        WHERE id = ?
        "#,
    )
    .bind(new_college)
    .bind(&new_team_name)
    .bind(req.team_id)
    .execute(&mut *tx)
    .await;

    if let Err(e) = update_res {
        if is_unique_violation(&e) {
            return Err(unprocessable("该学院在此项目下已报名参赛队伍"));
        }
        return Err(e.into());
    }

    if let Some(members) = &req.members {
        sqlx::query("DELETE FROM fun_game_team_members WHERE team_id = ?")
            .bind(req.team_id)
            .execute(&mut *tx)
            .await?;
        insert_members(&mut tx, req.team_id, members).await?;
    }

    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn delete_team(
    State(state): State<AppState>,
    Json(req): Json<DeleteTeamReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let mut tx = state.mysql_pool.begin().await?;
    sqlx::query("DELETE FROM fun_game_results WHERE team_id = ?")
        .bind(req.team_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM fun_game_team_members WHERE team_id = ?")
        .bind(req.team_id)
        .execute(&mut *tx)
        .await?;
    let result = sqlx::query("DELETE FROM fun_game_teams WHERE id = ?")
        .bind(req.team_id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(not_found("参赛队伍不存在"));
    }
    tx.commit().await?;
    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn get_team_list(
    State(state): State<AppState>,
    Json(req): Json<TeamListReq>,
) -> Result<Json<FunApiResponse<Vec<FunTeamVO>>>, ApiError<()>> {
    let teams = sqlx::query_as::<_, TeamRow>(
        r#"
        SELECT id AS team_id, college, team_name, road
        FROM fun_game_teams
        WHERE event_id = ?
        ORDER BY road IS NULL, road ASC, id ASC
        "#,
    )
    .bind(req.event_id)
    .fetch_all(&state.mysql_pool)
    .await?;

    let mut result = Vec::with_capacity(teams.len());
    for t in teams {
        let members = sqlx::query_as::<_, FunMemberVO>(
            r#"
            SELECT name, student_number, college
            FROM fun_game_team_members
            WHERE team_id = ?
            ORDER BY id ASC
            "#,
        )
        .bind(t.team_id)
        .fetch_all(&state.mysql_pool)
        .await?;
        result.push(FunTeamVO {
            team_id: t.team_id,
            college: t.college,
            team_name: t.team_name,
            road: t.road,
            members,
        });
    }

    Ok(Json(FunApiResponse::success(result)))
}
