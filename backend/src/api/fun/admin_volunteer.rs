use axum::Json;
use axum::extract::State;

use crate::app::AppState;
use crate::error::ApiError;

use super::common::{
    db_to_roads, ensure_game_exists, is_unique_violation, normalize_position, not_found,
    roads_to_db, unprocessable,
};
use super::dto::{
    CreateVolunteerReq, DeleteVolunteerReq, ImportVolunteersReq, UpdateVolunteerReq,
    VolunteerListReq,
};
use super::response::FunApiResponse;
use super::vo::{FunVolunteerRow, FunVolunteerVO, ImportCountVO, VolunteerIdVO};

fn to_vo(row: FunVolunteerRow) -> FunVolunteerVO {
    FunVolunteerVO {
        volunteer_id: row.volunteer_id,
        name: row.name,
        student_number: row.student_number,
        position: row.position,
        road: db_to_roads(row.db_road),
    }
}

pub async fn get_volunteer_list(
    State(state): State<AppState>,
    Json(req): Json<VolunteerListReq>,
) -> Result<Json<FunApiResponse<Vec<FunVolunteerVO>>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    let rows = sqlx::query_as::<_, FunVolunteerRow>(
        r#"
        SELECT id AS volunteer_id, name, student_number, position, road AS db_road
        FROM fun_game_volunteers
        WHERE competition_id = ?
        ORDER BY id ASC
        "#,
    )
    .bind(&req.competition_id)
    .fetch_all(&state.mysql_pool)
    .await?;

    Ok(Json(FunApiResponse::success(
        rows.into_iter().map(to_vo).collect(),
    )))
}

pub async fn create_volunteer(
    State(state): State<AppState>,
    Json(req): Json<CreateVolunteerReq>,
) -> Result<Json<FunApiResponse<VolunteerIdVO>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    if req.name.trim().is_empty() || req.student_number.trim().is_empty() {
        return Err(unprocessable("姓名和学号不能为空"));
    }
    if req.password.trim().is_empty() {
        return Err(unprocessable("密码不能为空"));
    }
    let position = normalize_position(&req.position)?;
    let db_road = roads_to_db(&req.road)?;

    let result = sqlx::query(
        r#"
        INSERT INTO fun_game_volunteers (competition_id, name, student_number, password, position, road)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&req.competition_id)
    .bind(req.name.trim())
    .bind(req.student_number.trim())
    .bind(req.password.trim())
    .bind(&position)
    .bind(db_road)
    .execute(&state.mysql_pool)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            unprocessable("该学号在此活动下已存在志愿者记录")
        } else {
            ApiError::from(e)
        }
    })?;

    Ok(Json(FunApiResponse::success(VolunteerIdVO {
        volunteer_id: result.last_insert_id() as i64,
    })))
}

pub async fn update_volunteer(
    State(state): State<AppState>,
    Json(req): Json<UpdateVolunteerReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let row = sqlx::query_as::<_, (String, String, String, String, i8)>(
        "SELECT name, student_number, password, position, road FROM fun_game_volunteers WHERE id = ?",
    )
    .bind(req.volunteer_id)
    .fetch_optional(&state.mysql_pool)
    .await?;
    let Some((old_name, old_sn, old_pwd, old_pos, old_road)) = row else {
        return Err(not_found("志愿者不存在"));
    };

    let name = req.name.as_deref().map(str::trim).unwrap_or(&old_name);
    let student_number = req
        .student_number
        .as_deref()
        .map(str::trim)
        .unwrap_or(&old_sn);
    let password = req.password.as_deref().map(str::trim).unwrap_or(&old_pwd);
    let position = match req.position.as_deref() {
        Some(p) => normalize_position(p)?,
        None => old_pos,
    };
    let db_road = match &req.road {
        Some(roads) => roads_to_db(roads)?,
        None => old_road,
    };

    if name.is_empty() || student_number.is_empty() || password.is_empty() {
        return Err(unprocessable("姓名、学号和密码不能为空"));
    }

    sqlx::query(
        r#"
        UPDATE fun_game_volunteers
        SET name = ?, student_number = ?, password = ?, position = ?, road = ?
        WHERE id = ?
        "#,
    )
    .bind(name)
    .bind(student_number)
    .bind(password)
    .bind(position)
    .bind(db_road)
    .bind(req.volunteer_id)
    .execute(&state.mysql_pool)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            unprocessable("该学号在此活动下已存在志愿者记录")
        } else {
            ApiError::from(e)
        }
    })?;

    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn delete_volunteer(
    State(state): State<AppState>,
    Json(req): Json<DeleteVolunteerReq>,
) -> Result<Json<FunApiResponse<()>>, ApiError<()>> {
    let result = sqlx::query("DELETE FROM fun_game_volunteers WHERE id = ?")
        .bind(req.volunteer_id)
        .execute(&state.mysql_pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(not_found("志愿者不存在"));
    }
    Ok(Json(FunApiResponse::success_empty()))
}

pub async fn import_volunteers(
    State(state): State<AppState>,
    Json(req): Json<ImportVolunteersReq>,
) -> Result<Json<FunApiResponse<ImportCountVO>>, ApiError<()>> {
    ensure_game_exists(&state.mysql_pool, &req.competition_id).await?;
    if req.volunteers.is_empty() {
        return Ok(Json(FunApiResponse::success(ImportCountVO {
            imported_count: 0,
        })));
    }

    let mut prepared = Vec::with_capacity(req.volunteers.len());
    for v in &req.volunteers {
        if v.name.trim().is_empty() || v.student_number.trim().is_empty() {
            return Err(unprocessable("志愿者姓名和学号不能为空"));
        }
        if v.password.trim().is_empty() {
            return Err(unprocessable("志愿者密码不能为空"));
        }
        let position = normalize_position(&v.position)?;
        let db_road = roads_to_db(&v.road)?;
        prepared.push((v.name.trim(), v.student_number.trim(), v.password.trim(), position, db_road));
    }

    let mut tx = state.mysql_pool.begin().await?;
    for (name, sn, pwd, position, db_road) in &prepared {
        let res = sqlx::query(
            r#"
            INSERT INTO fun_game_volunteers (competition_id, name, student_number, password, position, road)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&req.competition_id)
        .bind(name)
        .bind(sn)
        .bind(pwd)
        .bind(position)
        .bind(db_road)
        .execute(&mut *tx)
        .await;

        if let Err(e) = res {
            if is_unique_violation(&e) {
                return Err(unprocessable(format!("学号 {sn} 在此活动下重复")));
            }
            return Err(e.into());
        }
    }
    tx.commit().await?;

    Ok(Json(FunApiResponse::success(ImportCountVO {
        imported_count: prepared.len() as i64,
    })))
}
