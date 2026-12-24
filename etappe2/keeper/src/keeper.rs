use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use figures::{
    checkpoint::{Checkpoint, Fate},
    custody::{Custody, CustodyError},
    death::DeathRules,
    protocol::{Action, Request, Response, Seat},
    social::{Audience, Channel, Line},
    state::FigureId,
};
use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::{
    checkpoints, database,
    error::{KeeperError, Result},
    feed::Feed,
    figures_table,
    groups::{self, Invites},
    levels,
};

const MAX_TEXT_CHARS: usize = 256;

pub struct Settings {
    pub start_level: String,
    pub death_rules: DeathRules,
}

/// Answers all requests, one after the other, each in its own transaction.
pub struct Keeper {
    connection: Connection,
    desk: Desk,
}

struct Desk {
    settings: Settings,
    feed: Feed,
    invites: Invites,
}

impl Keeper {
    pub fn open(path: &Path, settings: Settings) -> Result<Self> {
        let era = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |since| since.as_nanos() as u64);
        Ok(Self {
            connection: database::open(path)?,
            desk: Desk {
                settings,
                feed: Feed::new(era),
                invites: Invites::default(),
            },
        })
    }

    pub fn handle(&mut self, request: &Request) -> Response {
        match self.answer(request) {
            Ok(response) => response,
            Err(KeeperError::Refused(refusal)) => Response::Refused(refusal),
            Err(error) => Response::Failed(error.to_string()),
        }
    }

    fn answer(&mut self, request: &Request) -> Result<Response> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let response = match request {
            Request::LevelStarted { level } => {
                let (session, ground) = levels::start(&transaction, level)?;
                Response::Started { session, ground }
            }
            Request::Act { seat, action } => {
                levels::require_seat(&transaction, seat)?;
                self.desk.act(&transaction, seat, action)?
            }
        };
        transaction.commit()?;
        Ok(response)
    }
}

impl Desk {
    fn act(&mut self, transaction: &Transaction, seat: &Seat, action: &Action) -> Result<Response> {
        match action {
            Action::Enter { account, name } => {
                figures_table::remember_account(transaction, account, name)?;
                return self.enter(transaction, &seat.level, account);
            }
            Action::Save(checkpoint) => self.save(transaction, seat, checkpoint)?,
            Action::TurnBack { figure } => turn_back(transaction, &seat.level, *figure)?,
            Action::Say {
                account,
                channel,
                text,
            } => self.say(transaction, account, *channel, text)?,
            Action::Group { account, action } => groups::act(
                transaction,
                &mut self.invites,
                &mut self.feed,
                account,
                action,
            )?,
            Action::Listen { cursor } => {
                let (cursor, messages) = self.feed.since(*cursor);
                return Ok(Response::News { cursor, messages });
            }
        }
        Ok(Response::Done)
    }

    fn enter(&self, transaction: &Transaction, level: &str, account: &str) -> Result<Response> {
        let Some(figure) = figures_table::living_figure_of(transaction, account)? else {
            return self.create(transaction, level, account);
        };
        let custody = match figure.custody.enter(level) {
            Ok(custody) => custody,
            Err(CustodyError::Elsewhere { level }) => return Ok(Response::Elsewhere { level }),
            Err(error) => return Err(error.into()),
        };
        figures_table::set_custody(transaction, figure.id, &custody)?;
        Ok(Response::Entered {
            figure: figure.id,
            origin: Box::new(figures_table::origin(transaction, figure)?),
        })
    }

    fn create(&self, transaction: &Transaction, level: &str, account: &str) -> Result<Response> {
        if level != self.settings.start_level {
            return Ok(Response::Elsewhere {
                level: self.settings.start_level.clone(),
            });
        }
        let custody = Custody::Online {
            level: level.to_owned(),
        };
        let id = figures_table::create(transaction, account, &custody)?;
        let figure = figures_table::living_figure(transaction, id)?;
        Ok(Response::Entered {
            figure: id,
            origin: Box::new(figures_table::origin(transaction, figure)?),
        })
    }

    fn save(
        &mut self,
        transaction: &Transaction,
        seat: &Seat,
        checkpoint: &Checkpoint,
    ) -> Result<()> {
        let rules = self.settings.death_rules;
        if !checkpoints::apply(transaction, seat, checkpoint, rules)? {
            return Ok(());
        }
        for entry in &checkpoint.figures {
            if let Fate::Dies(report) = &entry.fate {
                let name = figures_table::name_of(transaction, entry.figure)?;
                let line = Line::Notice(format!("{name} ist gefallen: {}", report.cause));
                self.feed.publish(Audience::Everyone, line);
            }
        }
        Ok(())
    }

    fn say(
        &mut self,
        transaction: &Transaction,
        account: &str,
        channel: Channel,
        text: &str,
    ) -> Result<()> {
        let audience = match channel {
            Channel::Everyone => Audience::Everyone,
            Channel::Group => Audience::Accounts(groups::companions(transaction, account)?),
        };
        if audience == Audience::Accounts(Vec::new()) {
            self.feed.tell(account, "Du bist in keiner Gruppe.");
            return Ok(());
        }
        let line = Line::Chat {
            channel,
            author: groups::name_of(transaction, account)?,
            text: tidy(text),
        };
        self.feed.publish(audience, line);
        Ok(())
    }
}

fn turn_back(transaction: &Transaction, level: &str, figure: FigureId) -> Result<()> {
    let figure = figures_table::living_figure(transaction, figure)?;
    let custody = figure.custody.turn_back(level)?;
    figures_table::set_custody(transaction, figure.id, &custody)
}

fn tidy(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_control())
        .take(MAX_TEXT_CHARS)
        .collect()
}
