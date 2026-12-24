//! Reads the death log of the keeper. The connection cannot write, so it never blocks a level.

use std::{path::Path, time::Duration};

use figures::death::DeathReport;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use crate::error::Result;

const BUSY_TIMEOUT: Duration = Duration::from_millis(200);
const SHOWN_DEATHS: usize = 10;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FigureBook {
    pub living: u32,
    pub deaths: Vec<Death>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Death {
    pub at: u64,
    pub name: String,
    pub level: String,
    pub cause: String,
    /// False if the death was taken back because the server was to blame.
    pub counted: bool,
    pub mean_tick_ms: f32,
    pub ping_ms: u32,
}

impl FigureBook {
    pub fn read(database: &Path) -> Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let connection = Connection::open_with_flags(database, flags)?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        let living =
            connection.query_row("SELECT count(*) FROM figure WHERE alive = 1", [], |row| {
                row.get(0)
            })?;
        let mut query = connection.prepare(
            "SELECT death.at, account.name, death.level, death.counted, death.report
             FROM death
             JOIN figure ON figure.id = death.figure
             JOIN account ON account.id = figure.account
             ORDER BY death.id DESC LIMIT ?1",
        )?;
        let mut rows = query.query([SHOWN_DEATHS])?;
        let mut deaths = Vec::new();
        while let Some(row) = rows.next()? {
            let report: DeathReport = serde_json::from_str(&row.get::<_, String>(4)?)?;
            deaths.push(Death {
                at: row.get(0)?,
                name: row.get(1)?,
                level: row.get(2)?,
                counted: row.get(3)?,
                cause: report.cause,
                mean_tick_ms: report.ticks.mean_ms,
                ping_ms: report.ping_ms,
            });
        }
        Ok(Self { living, deaths })
    }
}
