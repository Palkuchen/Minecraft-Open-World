//! Reads the database like an auditor: who lives, who died, and where every unique item is.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use eyre::Result;
use figures::{
    custody::Custody,
    death::{DeathReport, Heritage},
    item::{GroundItem, Nbt, NbtTag},
    state::{Belongings, FigureId},
};
use rusqlite::{Connection, OpenFlags, Row};
use serde_json::from_str;

use crate::world::{COMMON_KIT, TOKEN_PREFIX, TOKENS_IN_KIT, token};

pub struct FigureRecord {
    pub id: FigureId,
    pub account: String,
    pub custody: Custody,
    pub belongings: Belongings,
}

pub struct DeathRecord {
    pub figure: FigureId,
    pub is_counted: bool,
    pub report: DeathReport,
    pub lost: Option<Belongings>,
}

/// One consistent look at everything that is saved.
pub struct Ledger {
    pub living: Vec<FigureRecord>,
    pub deaths: Vec<DeathRecord>,
    pub ground: Vec<(String, GroundItem)>,
    heritage: Vec<Heritage>,
    /// Every figure that was saved at least once. Only those have brought their items into play.
    ever_saved: Vec<FigureId>,
}

impl Ledger {
    pub fn read(database: &Path) -> Result<Self> {
        let mut connection = Connection::open_with_flags(
            database,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        let transaction = connection.transaction()?;
        let living = rows(
            &transaction,
            "SELECT id, account, custody, belongings FROM figure
             WHERE alive = 1 AND belongings IS NOT NULL ORDER BY id",
            |row| {
                Ok(FigureRecord {
                    id: row.get(0)?,
                    account: row.get(1)?,
                    custody: from_str(&row.get::<_, String>(2)?)?,
                    belongings: from_str(&row.get::<_, String>(3)?)?,
                })
            },
        )?;
        let deaths = rows(
            &transaction,
            "SELECT figure, counted, report, belongings FROM death ORDER BY id",
            |row| {
                let lost: Option<String> = row.get(3)?;
                Ok(DeathRecord {
                    figure: row.get(0)?,
                    is_counted: row.get(1)?,
                    report: from_str(&row.get::<_, String>(2)?)?,
                    lost: lost.map(|text| from_str(&text)).transpose()?,
                })
            },
        )?;
        let ground = rows(&transaction, "SELECT level, item FROM ground_item", |row| {
            Ok((row.get(0)?, from_str(&row.get::<_, String>(1)?)?))
        })?;
        let heritage = rows(
            &transaction,
            "SELECT heritage FROM account WHERE heritage IS NOT NULL",
            |row| Ok(from_str(&row.get::<_, String>(0)?)?),
        )?;
        let ever_saved = rows(
            &transaction,
            "SELECT id FROM figure WHERE saved_at IS NOT NULL",
            |row| Ok(row.get(0)?),
        )?;
        Ok(Self {
            living,
            deaths,
            ground,
            heritage,
            ever_saved,
        })
    }

    pub fn figure_of(&self, account: &str) -> Option<&FigureRecord> {
        self.living.iter().find(|figure| figure.account == account)
    }

    /// Names every item that is missing, exists twice or came from nowhere.
    pub fn audit(&self) -> Vec<String> {
        let mut problems = self.audit_tokens();
        problems.extend(self.audit_common_items());
        problems
    }

    fn audit_common_items(&self) -> Vec<String> {
        let mut counts: BTreeMap<&str, i32> = BTreeMap::new();
        let items = self.all_items();
        for (_, item) in &items {
            *counts.entry(kind_of(item)).or_default() += count_of(item);
        }
        let mut problems = Vec::new();
        for (kind, in_kit) in COMMON_KIT {
            let expected = in_kit * self.ever_saved.len() as i32;
            let found = counts.get(kind).copied().unwrap_or(0);
            if found != expected {
                problems.push(format!("{found} instead of {expected} {kind}"));
            }
        }
        problems
    }

    fn audit_tokens(&self) -> Vec<String> {
        let mut places: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (place, item) in self.all_items() {
            if let Some(name) = token_in(item) {
                places.entry(name).or_default().push(place);
            }
        }
        let expected: BTreeSet<String> = self
            .ever_saved
            .iter()
            .flat_map(|figure| (0..TOKENS_IN_KIT).map(|number| token(*figure, number)))
            .collect();
        let mut problems: Vec<String> = expected
            .iter()
            .filter(|name| !places.contains_key(*name))
            .map(|name| format!("{name} is missing"))
            .collect();
        for (name, places) in places {
            if places.len() > 1 {
                problems.push(format!("{name} exists {} times: {places:?}", places.len()));
            }
            if !expected.contains(&name) {
                problems.push(format!("{name} came from nowhere"));
            }
        }
        problems
    }

    pub fn tokens_on_ground(&self, level: &str) -> BTreeSet<String> {
        let here = self.ground.iter().filter(|(place, _)| place == level);
        here.filter_map(|(_, item)| token_in(&item.item)).collect()
    }

    /// Counts the unique items that a figure owns, or owned when it died, but did not bring along.
    pub fn tokens_handed_over(&self) -> usize {
        let living = self
            .living
            .iter()
            .map(|figure| (figure.id, &figure.belongings));
        let dead = self
            .deaths
            .iter()
            .filter_map(|death| Some((death.figure, death.lost.as_ref()?)));
        living
            .chain(dead)
            .map(|(figure, belongings)| {
                let own = format!("{TOKEN_PREFIX}{figure}-");
                let tokens = items_of(belongings).filter_map(token_in);
                tokens.filter(|token| !token.starts_with(&own)).count()
            })
            .sum()
    }

    pub fn tokens_expected(&self) -> usize {
        self.ever_saved.len() * usize::from(TOKENS_IN_KIT)
    }

    fn all_items(&self) -> Vec<(String, &Nbt)> {
        let mut items = Vec::new();
        for figure in &self.living {
            let place = format!("figure {}", figure.id);
            items.extend(items_of(&figure.belongings).map(|item| (place.clone(), item)));
        }
        for death in &self.deaths {
            let place = format!("death of {}", death.figure);
            let lost = death.lost.iter().flat_map(items_of);
            items.extend(lost.map(|item| (place.clone(), item)));
        }
        for (level, item) in &self.ground {
            items.push((format!("ground of {level}"), &item.item));
        }
        for heritage in &self.heritage {
            let kept = heritage.storage.iter().map(|entry| &entry.item);
            items.extend(kept.map(|item| ("heritage".to_owned(), item)));
        }
        items
    }
}

impl FigureRecord {
    /// The unique items this figure carries, without its storage.
    pub fn tokens(&self) -> BTreeSet<String> {
        let carried = self.belongings.inventory.iter().map(|entry| &entry.item);
        let items = carried.chain(&self.belongings.loose);
        items.filter_map(token_in).collect()
    }
}

fn items_of(belongings: &Belongings) -> impl Iterator<Item = &Nbt> {
    let slots = belongings.inventory.iter().chain(&belongings.storage);
    slots.map(|entry| &entry.item).chain(&belongings.loose)
}

fn root_tag<'a>(item: &'a Nbt, name: &str) -> Option<&'a NbtTag> {
    let NbtTag::Compound(entries) = item.tags.get(item.root as usize)? else {
        return None;
    };
    let (_, index) = entries.iter().find(|(key, _)| key == name)?;
    item.tags.get(*index as usize)
}

fn kind_of(item: &Nbt) -> &str {
    match root_tag(item, "id") {
        Some(NbtTag::String(kind)) => kind,
        _ => "",
    }
}

fn count_of(item: &Nbt) -> i32 {
    match root_tag(item, "count") {
        Some(NbtTag::Int(count)) => *count,
        _ => 1,
    }
}

fn token_in(item: &Nbt) -> Option<String> {
    item.tags.iter().find_map(|tag| match tag {
        NbtTag::String(text) => {
            let start = text.find(TOKEN_PREFIX)?;
            let number = &text[start + TOKEN_PREFIX.len()..];
            let is_part = |letter: char| letter.is_ascii_digit() || letter == '-';
            let end = number.find(|letter| !is_part(letter));
            Some(format!(
                "{TOKEN_PREFIX}{}",
                &number[..end.unwrap_or(number.len())]
            ))
        }
        _ => None,
    })
}

fn rows<T>(connection: &Connection, sql: &str, read: impl Fn(&Row) -> Result<T>) -> Result<Vec<T>> {
    let mut query = connection.prepare(sql)?;
    let mut rows = query.query([])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        found.push(read(row)?);
    }
    Ok(found)
}
