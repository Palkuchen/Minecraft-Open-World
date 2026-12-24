use figures::{
    checkpoint::{Checkpoint, Fate, FigureEntry},
    death::DeathRules,
    protocol::{Refusal, Seat},
};
use rusqlite::Transaction;

use crate::{
    deaths,
    error::Result,
    figures_table::{self, LivingFigure},
    levels,
};

/// Applies a whole checkpoint. Returns false if exactly this one was applied before.
pub fn apply(
    transaction: &Transaction,
    seat: &Seat,
    checkpoint: &Checkpoint,
    rules: DeathRules,
) -> Result<bool> {
    let last = levels::require_seat(transaction, seat)?;
    if checkpoint.sequence == last {
        return Ok(false);
    }
    if checkpoint.sequence != last + 1 {
        return Err(Refusal::WrongSequence {
            last,
            got: checkpoint.sequence,
        }
        .into());
    }
    for entry in &checkpoint.figures {
        apply_entry(transaction, &seat.level, entry, rules)?;
    }
    for spared in &checkpoint.spared {
        deaths::record(
            transaction,
            &seat.level,
            spared.figure,
            &spared.report,
            None,
        )?;
    }
    levels::replace_ground(transaction, &seat.level, &checkpoint.ground)?;
    levels::set_sequence(transaction, &seat.level, checkpoint.sequence)?;
    Ok(true)
}

fn apply_entry(
    transaction: &Transaction,
    level: &str,
    entry: &FigureEntry,
    rules: DeathRules,
) -> Result<()> {
    let figure = figures_table::living_figure(transaction, entry.figure)?;
    figure.custody.require_online(level)?;
    let custody = match &entry.fate {
        Fate::Stays => figure.custody.clone(),
        Fate::Leaves => figure.custody.rest(level)?,
        Fate::Travels { to } => figure.custody.travel(level, to)?,
        Fate::Dies(report) => {
            let (lost, heritage) = rules.settle(entry.belongings.clone());
            deaths::record(transaction, level, figure.id, report, Some(&lost))?;
            return figures_table::bury(transaction, &figure, &heritage);
        }
    };
    save_living(transaction, &figure, entry)?;
    figures_table::set_custody(transaction, figure.id, &custody)
}

fn save_living(
    transaction: &Transaction,
    figure: &LivingFigure,
    entry: &FigureEntry,
) -> Result<()> {
    figures_table::save(transaction, figure, &entry.belongings, entry.body.as_ref())
}
