use figures::{
    custody::Custody,
    death::Heritage,
    protocol::{Origin, Refusal},
    state::{Belongings, Body, FigureId, FigureState},
};
use rusqlite::{OptionalExtension, Row, Transaction, params};
use serde::{Serialize, de::DeserializeOwned};

use crate::error::Result;

pub struct LivingFigure {
    pub id: FigureId,
    pub account: String,
    pub custody: Custody,
    state: Option<FigureState>,
}

const COLUMNS: &str = "id, account, custody, belongings, body";

pub fn remember_account(transaction: &Transaction, account: &str, name: &str) -> Result<()> {
    transaction.execute(
        "INSERT INTO account (id, name) VALUES (?1, ?2)
         ON CONFLICT (id) DO UPDATE SET name = excluded.name",
        [account, name],
    )?;
    Ok(())
}

pub fn living_figure_of(transaction: &Transaction, account: &str) -> Result<Option<LivingFigure>> {
    select(transaction, "account = ?1 AND alive = 1", account)
}

pub fn living_figure(transaction: &Transaction, id: FigureId) -> Result<LivingFigure> {
    let figure = select(transaction, "id = ?1 AND alive = 1", id)?;
    Ok(figure.ok_or(Refusal::UnknownFigure)?)
}

pub fn create(transaction: &Transaction, account: &str, custody: &Custody) -> Result<FigureId> {
    transaction.execute(
        "INSERT INTO figure (account, custody) VALUES (?1, ?2)",
        params![account, to_json(custody)?],
    )?;
    Ok(transaction.last_insert_rowid())
}

/// A figure that was never saved starts again, still with everything it inherited.
pub fn origin(transaction: &Transaction, figure: LivingFigure) -> Result<Origin> {
    if let Some(state) = figure.state {
        return Ok(Origin::Known(state));
    }
    let heritage: Option<String> = transaction.query_row(
        "SELECT heritage FROM account WHERE id = ?1",
        [&figure.account],
        |row| row.get(0),
    )?;
    let heritage = heritage
        .map(|text| serde_json::from_str(&text))
        .transpose()?;
    Ok(Origin::New(heritage.unwrap_or_default()))
}

pub fn set_custody(transaction: &Transaction, id: FigureId, custody: &Custody) -> Result<()> {
    transaction.execute(
        "UPDATE figure SET custody = ?2 WHERE id = ?1",
        params![id, to_json(custody)?],
    )?;
    Ok(())
}

pub fn save(
    transaction: &Transaction,
    figure: &LivingFigure,
    belongings: &Belongings,
    body: Option<&Body>,
) -> Result<()> {
    if figure.state.is_none() {
        if body.is_none() {
            return Err(Refusal::NoBody.into());
        }
        set_heritage(transaction, &figure.account, None)?;
    }
    transaction.execute(
        "UPDATE figure SET belongings = ?2, body = coalesce(?3, body), saved_at = unixepoch()
         WHERE id = ?1",
        params![
            figure.id,
            to_json(belongings)?,
            body.map(to_json).transpose()?
        ],
    )?;
    Ok(())
}

pub fn bury(transaction: &Transaction, figure: &LivingFigure, heritage: &Heritage) -> Result<()> {
    transaction.execute(
        "UPDATE figure SET alive = 0, belongings = NULL, saved_at = unixepoch() WHERE id = ?1",
        [figure.id],
    )?;
    set_heritage(transaction, &figure.account, Some(heritage))
}

pub fn free_after_restart(transaction: &Transaction, level: &str) -> Result<()> {
    let mut query =
        transaction.prepare("SELECT id, custody FROM figure WHERE alive = 1 ORDER BY id")?;
    let rows = query.query_map([], |row| Ok((row.get(0)?, json_column(row, 1)?)))?;
    let figures: Vec<(FigureId, Custody)> = rows.collect::<rusqlite::Result<_>>()?;
    for (id, custody) in figures {
        if let Some(freed) = custody.after_restart_of(level) {
            set_custody(transaction, id, &freed)?;
        }
    }
    Ok(())
}

pub fn name_of(transaction: &Transaction, figure: FigureId) -> Result<String> {
    Ok(transaction.query_row(
        "SELECT account.name FROM account JOIN figure ON figure.account = account.id
         WHERE figure.id = ?1",
        [figure],
        |row| row.get(0),
    )?)
}

fn set_heritage(
    transaction: &Transaction,
    account: &str,
    heritage: Option<&Heritage>,
) -> Result<()> {
    transaction.execute(
        "UPDATE account SET heritage = ?2 WHERE id = ?1",
        params![account, heritage.map(to_json).transpose()?],
    )?;
    Ok(())
}

fn select(
    transaction: &Transaction,
    condition: &str,
    key: impl rusqlite::ToSql,
) -> Result<Option<LivingFigure>> {
    let sql = format!("SELECT {COLUMNS} FROM figure WHERE {condition}");
    let mut query = transaction.prepare_cached(&sql)?;
    Ok(query.query_row([key], read_figure).optional()?)
}

fn read_figure(row: &Row) -> rusqlite::Result<LivingFigure> {
    let belongings: Option<String> = row.get(3)?;
    let state = match belongings {
        Some(_) => Some(FigureState {
            belongings: json_column(row, 3)?,
            body: json_column(row, 4)?,
        }),
        None => None,
    };
    Ok(LivingFigure {
        id: row.get(0)?,
        account: row.get(1)?,
        custody: json_column(row, 2)?,
        state,
    })
}

fn to_json<T: Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}

pub fn json_column<T: DeserializeOwned>(row: &Row, index: usize) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    serde_json::from_str(&text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}
