use sqlx::FromRow;

use crate::error::ApiError;
use sqlx::MySql;

pub const POINTS_TABLE: [i32; 8] = [9, 7, 6, 5, 4, 3, 2, 1];

#[derive(Debug, Clone, FromRow)]
pub struct ScoreRow {
    pub id: i64,
    pub raw_score: Option<f64>,
    pub is_valid: bool,
}

pub fn compute_ranking(rows: &[ScoreRow], sort_direction: i32) -> Vec<(i64, Option<i32>, i32)> {
    let mut valid: Vec<(&ScoreRow, f64)> = rows
        .iter()
        .filter_map(|r| {
            if r.is_valid {
                r.raw_score.map(|s| (r, s))
            } else {
                None
            }
        })
        .collect();

    valid.sort_by(|a, b| {
        let ord = a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal);
        if sort_direction == 1 { ord.reverse() } else { ord }
    });

    let mut result: Vec<(i64, Option<i32>, i32)> = Vec::with_capacity(rows.len());
    let mut rank_map = std::collections::HashMap::new();
    for (idx, (row, _)) in valid.into_iter().enumerate() {
        let ranking = (idx + 1) as i32;
        let points = POINTS_TABLE.get(idx).copied().unwrap_or(0);
        rank_map.insert(row.id, (Some(ranking), points));
    }

    for row in rows {
        if let Some(&(ranking, points)) = rank_map.get(&row.id) {
            result.push((row.id, ranking, points));
        } else {
            result.push((row.id, None, 0));
        }
    }
    result
}

pub async fn recalc_in_tx(
    tx: &mut sqlx::Transaction<'_, MySql>,
    event_id: i64,
    round: i32,
) -> Result<(), ApiError<()>> {
    let sort_direction = sqlx::query_scalar::<_, i32>(
        "SELECT CAST(sort_direction AS SIGNED) FROM fun_game_events WHERE id = ?",
    )
    .bind(event_id)
    .fetch_one(&mut **tx)
    .await?;

    let rows = sqlx::query_as::<_, ScoreRow>(
        "SELECT id, CAST(raw_score AS DOUBLE) AS raw_score, is_valid FROM fun_game_results WHERE event_id = ? AND round = ?",
    )
    .bind(event_id)
    .bind(round)
    .fetch_all(&mut **tx)
    .await?;

    for (id, ranking, points) in compute_ranking(&rows, sort_direction) {
        sqlx::query("UPDATE fun_game_results SET ranking = ?, points = ? WHERE id = ?")
            .bind(ranking)
            .bind(points)
            .bind(id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
