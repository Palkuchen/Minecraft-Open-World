use figures::{
    death::DeathReport,
    state::{Belongings, FigureId},
};
use rusqlite::{Transaction, params};

use crate::error::Result;

/// A counted death also records what was lost, a spared one lost nothing.
pub fn record(
    transaction: &Transaction,
    level: &str,
    figure: FigureId,
    report: &DeathReport,
    lost: Option<&Belongings>,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO death (figure, level, counted, report, belongings) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            figure,
            level,
            lost.is_some(),
            serde_json::to_string(report)?,
            lost.map(serde_json::to_string).transpose()?
        ],
    )?;
    Ok(())
}
