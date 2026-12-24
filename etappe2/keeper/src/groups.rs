//! Groups belong to accounts, so they survive level changes, restarts and even death.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use figures::{
    custody::Custody,
    social::{Audience, GroupAction, Line},
};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::{error::Result, feed::Feed, figures_table::json_column};

pub const MAX_MEMBERS: usize = 8;
const INVITE_LIFETIME: Duration = Duration::from_secs(60);

struct Invite {
    host: String,
    sent: Instant,
}

#[derive(Default)]
pub struct Invites(HashMap<String, Invite>);

struct Member {
    account: String,
    name: String,
    custody: Option<Custody>,
}

pub fn act(
    transaction: &Transaction,
    invites: &mut Invites,
    feed: &mut Feed,
    account: &str,
    action: &GroupAction,
) -> Result<()> {
    match action {
        GroupAction::Invite { name } => invite(transaction, invites, feed, account, name),
        GroupAction::Accept => accept(transaction, invites, feed, account),
        GroupAction::Leave => leave(transaction, feed, account),
        GroupAction::Show => show(transaction, feed, account),
    }
}

/// Everyone who shares a group with `account`, or nobody if it has none.
pub fn companions(transaction: &Transaction, account: &str) -> Result<Vec<String>> {
    Ok(members(transaction, account)?
        .into_iter()
        .map(|member| member.account)
        .collect())
}

pub fn name_of(transaction: &Transaction, account: &str) -> Result<String> {
    let name = transaction
        .query_row("SELECT name FROM account WHERE id = ?1", [account], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(name.unwrap_or_else(|| account.to_owned()))
}

fn invite(
    transaction: &Transaction,
    invites: &mut Invites,
    feed: &mut Feed,
    host: &str,
    name: &str,
) -> Result<()> {
    let Some(guest) = online_account(transaction, name)? else {
        feed.tell(host, format!("{name} ist gerade nicht online."));
        return Ok(());
    };
    if guest == host {
        feed.tell(host, "Du kannst dich nicht selbst einladen.");
    } else if group_of(transaction, &guest)?.is_some() {
        feed.tell(host, format!("{name} ist schon in einer Gruppe."));
    } else if members(transaction, host)?.len() >= MAX_MEMBERS {
        feed.tell(
            host,
            format!("Deine Gruppe ist mit {MAX_MEMBERS} Mitgliedern voll."),
        );
    } else {
        let host_name = name_of(transaction, host)?;
        feed.tell(host, format!("{name} ist eingeladen."));
        feed.tell(
            &guest,
            format!("{host_name} lädt dich in eine Gruppe ein. Annehmen: /gruppe annehmen"),
        );
        let invite = Invite {
            host: host.to_owned(),
            sent: Instant::now(),
        };
        invites.0.insert(guest, invite);
    }
    Ok(())
}

fn accept(
    transaction: &Transaction,
    invites: &mut Invites,
    feed: &mut Feed,
    guest: &str,
) -> Result<()> {
    let invite = invites
        .0
        .remove(guest)
        .filter(|invite| invite.sent.elapsed() < INVITE_LIFETIME);
    let Some(Invite { host, .. }) = invite else {
        feed.tell(guest, "Du hast keine offene Einladung.");
        return Ok(());
    };
    if group_of(transaction, guest)?.is_some() {
        feed.tell(guest, "Verlasse zuerst deine Gruppe: /gruppe verlassen");
        return Ok(());
    }
    if members(transaction, &host)?.len() >= MAX_MEMBERS {
        feed.tell(guest, "Die Gruppe ist inzwischen voll.");
        return Ok(());
    }
    let group = match group_of(transaction, &host)? {
        Some(group) => group,
        None => found(transaction, &host)?,
    };
    join(transaction, guest, group)?;
    let name = name_of(transaction, guest)?;
    announce(
        transaction,
        feed,
        guest,
        format!("{name} ist jetzt in der Gruppe."),
    )
}

fn leave(transaction: &Transaction, feed: &mut Feed, account: &str) -> Result<()> {
    if group_of(transaction, account)?.is_none() {
        feed.tell(account, "Du bist in keiner Gruppe.");
        return Ok(());
    }
    let name = name_of(transaction, account)?;
    announce(
        transaction,
        feed,
        account,
        format!("{name} hat die Gruppe verlassen."),
    )?;
    transaction.execute("DELETE FROM group_member WHERE account = ?1", [account])?;
    transaction.execute(
        "DELETE FROM group_member WHERE group_id IN
         (SELECT group_id FROM group_member GROUP BY group_id HAVING count(*) = 1)",
        [],
    )?;
    Ok(())
}

fn show(transaction: &Transaction, feed: &mut Feed, account: &str) -> Result<()> {
    let members = members(transaction, account)?;
    if members.is_empty() {
        feed.tell(
            account,
            "Du bist in keiner Gruppe. Einladen: /gruppe einladen NAME",
        );
        return Ok(());
    }
    let list: Vec<String> = members.iter().map(describe).collect();
    feed.tell(account, format!("Gruppe: {}", list.join(", ")));
    Ok(())
}

fn describe(member: &Member) -> String {
    match &member.custody {
        Some(Custody::Online { level }) => format!("{} ({level})", member.name),
        Some(Custody::Travelling { to, .. }) => format!("{} (unterwegs nach {to})", member.name),
        Some(Custody::Resting { .. }) | None => format!("{} (offline)", member.name),
    }
}

fn announce(transaction: &Transaction, feed: &mut Feed, account: &str, text: String) -> Result<()> {
    let audience = Audience::Accounts(companions(transaction, account)?);
    feed.publish(audience, Line::Notice(text));
    Ok(())
}

fn found(transaction: &Transaction, host: &str) -> Result<i64> {
    let group = transaction.query_row(
        "SELECT coalesce(max(group_id), 0) + 1 FROM group_member",
        [],
        |row| row.get(0),
    )?;
    join(transaction, host, group)?;
    Ok(group)
}

fn join(transaction: &Transaction, account: &str, group: i64) -> Result<()> {
    transaction.execute(
        "INSERT INTO group_member (account, group_id) VALUES (?1, ?2)",
        params![account, group],
    )?;
    Ok(())
}

fn group_of(transaction: &Transaction, account: &str) -> Result<Option<i64>> {
    Ok(transaction
        .query_row(
            "SELECT group_id FROM group_member WHERE account = ?1",
            [account],
            |row| row.get(0),
        )
        .optional()?)
}

fn members(transaction: &Transaction, account: &str) -> Result<Vec<Member>> {
    let mut query = transaction.prepare_cached(
        "SELECT member.account, account.name, figure.custody
         FROM group_member AS own
         JOIN group_member AS member ON member.group_id = own.group_id
         JOIN account ON account.id = member.account
         LEFT JOIN figure ON figure.account = member.account AND figure.alive = 1
         WHERE own.account = ?1
         ORDER BY account.name",
    )?;
    let rows = query.query_map([account], |row| {
        let custody: Option<String> = row.get(2)?;
        Ok(Member {
            account: row.get(0)?,
            name: row.get(1)?,
            custody: custody.map(|_| json_column(row, 2)).transpose()?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn online_account(transaction: &Transaction, name: &str) -> Result<Option<String>> {
    let mut query = transaction.prepare_cached(
        "SELECT account.id, figure.custody
         FROM account JOIN figure ON figure.account = account.id AND figure.alive = 1
         WHERE account.name = ?1 COLLATE NOCASE",
    )?;
    let rows = query.query_map([name], |row| {
        Ok((row.get(0)?, json_column::<Custody>(row, 1)?))
    })?;
    for row in rows {
        let (account, custody) = row?;
        if !matches!(custody, Custody::Resting { .. }) {
            return Ok(Some(account));
        }
    }
    Ok(None)
}
