use figures::{
    item::GroundItem,
    protocol::{Refusal, Seat},
};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::{error::Result, figures_table};

/// Begins a new session. Requests of the previous run are refused from now on.
pub fn start(transaction: &Transaction, level: &str) -> Result<(i64, Vec<GroundItem>)> {
    let session = transaction.query_row(
        "INSERT INTO level (name, session, sequence) VALUES (?1, 1, 0)
         ON CONFLICT (name) DO UPDATE SET session = session + 1, sequence = 0
         RETURNING session",
        [level],
        |row| row.get(0),
    )?;
    figures_table::free_after_restart(transaction, level)?;
    Ok((session, ground(transaction, level)?))
}

/// Returns the number of the last checkpoint of this session.
pub fn require_seat(transaction: &Transaction, seat: &Seat) -> Result<u64> {
    let current: Option<(i64, u64)> = transaction
        .query_row(
            "SELECT session, sequence FROM level WHERE name = ?1",
            [&seat.level],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match current {
        Some((session, sequence)) if session == seat.session => Ok(sequence),
        _ => Err(Refusal::OldSession.into()),
    }
}

pub fn set_sequence(transaction: &Transaction, level: &str, sequence: u64) -> Result<()> {
    transaction.execute(
        "UPDATE level SET sequence = ?2 WHERE name = ?1",
        params![level, sequence],
    )?;
    Ok(())
}

pub fn replace_ground(transaction: &Transaction, level: &str, items: &[GroundItem]) -> Result<()> {
    transaction.execute("DELETE FROM ground_item WHERE level = ?1", [level])?;
    let mut insert = transaction
        .prepare_cached("INSERT INTO ground_item (level, key, item) VALUES (?1, ?2, ?3)")?;
    for item in items {
        insert.execute(params![level, item.key, serde_json::to_string(item)?])?;
    }
    Ok(())
}

fn ground(transaction: &Transaction, level: &str) -> Result<Vec<GroundItem>> {
    let mut query =
        transaction.prepare_cached("SELECT item FROM ground_item WHERE level = ?1 ORDER BY key")?;
    let rows = query.query_map([level], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}
