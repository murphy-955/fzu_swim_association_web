use serde::Deserialize;
use sqlx::{Executor, MySql};

use crate::api::business_code::BusinessCode;
use crate::error::ApiError;

pub fn bad_request(msg: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::BadRequest, vec![]);
    err.message = msg.into();
    err
}

pub fn unprocessable(msg: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::UnprocessableEntity, vec![]);
    err.message = msg.into();
    err
}

pub fn not_found(msg: impl Into<String>) -> ApiError<()> {
    let mut err = ApiError::new(BusinessCode::NotFound, vec![]);
    err.message = msg.into();
    err
}

pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db_err) if db_err.is_unique_violation())
}

pub async fn ensure_game_exists<'e, E>(executor: E, competition_id: &str) -> Result<(), ApiError<()>>
where
    E: Executor<'e, Database = MySql>,
{
    let exists = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM fun_games WHERE competition_id = ? AND is_deleted = 0 LIMIT 1",
    )
    .bind(competition_id)
    .fetch_optional(executor)
    .await?;
    if exists.is_some() {
        Ok(())
    } else {
        Err(not_found("趣味运动会活动不存在"))
    }
}

pub fn normalize_datetime(input: &str) -> Result<String, ApiError<()>> {
    let s = input.trim();
    let (date_part, time_part) = if let Some((d, t)) = s.split_once('T') {
        (d, Some(t))
    } else if let Some((d, t)) = s.split_once(' ') {
        (d, Some(t))
    } else {
        (s, None)
    };

    let mut d_parts = date_part.split('-');
    let year: u32 = parse_num(d_parts.next(), 4)?;
    let month: u32 = parse_num(d_parts.next(), 2)?;
    let day: u32 = parse_num(d_parts.next(), 2)?;
    if d_parts.next().is_some() {
        return Err(bad_request(format!("时间格式不正确: {input}")));
    }
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return Err(bad_request(format!("日期无效: {input}")));
    }

    let (mut hour, mut minute, mut second) = (0u32, 0u32, 0u32);
    if let Some(t) = time_part {
        let t = t.split('.').next().unwrap_or(t);
        let t = t.trim_end_matches('Z');
        let mut t_parts = t.split(':');
        hour = parse_num(t_parts.next(), 2)?;
        minute = parse_num(t_parts.next(), 2)?;
        if let Some(sec) = t_parts.next() {
            second = sec.parse::<u32>().map_err(|_| bad_request(format!("时间格式不正确: {input}")))?;
        }
        if t_parts.next().is_some() {
            return Err(bad_request(format!("时间格式不正确: {input}")));
        }
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err(bad_request(format!("时间无效: {input}")));
    }

    Ok(format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"))
}

fn parse_num(part: Option<&str>, max_len: usize) -> Result<u32, ApiError<()>> {
    let p = part.ok_or_else(|| bad_request("时间格式不正确"))?;
    if p.is_empty() || p.len() > max_len || !p.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad_request("时间格式不正确"));
    }
    p.parse::<u32>().map_err(|_| bad_request("时间格式不正确"))
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub fn normalize_position(position: &str) -> Result<String, ApiError<()>> {
    match position.trim() {
        "EXECUTIVE_PRESIDENT" => Ok("EXECUTIVE_PRESIDENT".to_string()),
        "TIMER" => Ok("TIMER".to_string()),
        other => Err(unprocessable(format!("不支持的志愿者职位: {other}"))),
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RoadInput {
    List(Vec<i32>),
    Single(i32),
}

pub fn deserialize_roads<'de, D>(deserializer: D) -> Result<Vec<i32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let input = RoadInput::deserialize(deserializer)?;
    Ok(match input {
        RoadInput::List(v) => v,
        RoadInput::Single(v) => vec![v],
    })
}

pub fn deserialize_opt_roads<'de, D>(deserializer: D) -> Result<Option<Vec<i32>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let input = Option::<RoadInput>::deserialize(deserializer)?;
    Ok(input.map(|v| match v {
        RoadInput::List(list) => list,
        RoadInput::Single(single) => vec![single],
    }))
}

pub fn roads_to_db(roads: &[i32]) -> Result<i8, ApiError<()>> {
    let mut mask: u16 = 0;
    for &road in roads {
        if !(1..=8).contains(&road) {
            return Err(unprocessable("志愿者管理道次必须在 1-8 之间"));
        }
        mask |= 1u16 << (road - 1);
    }
    Ok(mask as u8 as i8)
}

pub fn db_to_roads(db_road: i8) -> Vec<i32> {
    let bits = db_road as u8;
    (1..=8)
        .filter(|&road| bits & (1u8 << (road - 1)) != 0)
        .collect()
}

pub fn road_allowed(db_road: i8, road: i32) -> bool {
    (1..=8).contains(&road) && (db_road as u8) & (1u8 << (road - 1)) != 0
}

pub fn normalize_team_name(name: Option<String>) -> Option<String> {
    name.and_then(|s| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datetime_formats() {
        assert_eq!(
            normalize_datetime("2026-04-20T08:00:00").unwrap(),
            "2026-04-20 08:00:00"
        );
        assert_eq!(
            normalize_datetime("2026-04-20").unwrap(),
            "2026-04-20 00:00:00"
        );
        assert!(normalize_datetime("2026-02-30").is_err());
    }

    #[test]
    fn road_bitmask_roundtrip() {
        assert_eq!(roads_to_db(&[1]).unwrap(), 1);
        let all = roads_to_db(&[1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!(db_to_roads(all), vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(roads_to_db(&[2, 3]).unwrap(), 6);
        assert_eq!(db_to_roads(6), vec![2, 3]);
    }
}
