#![allow(dead_code, reason = "each test binary uses only a part")]

use figures::{
    checkpoint::{Checkpoint, Fate, FigureEntry},
    death::{DeathReport, DeathRules},
    item::{GroundItem, Nbt, NbtTag, SlotItem},
    protocol::{Action, Origin, Request, Response, Seat},
    rules::lag::TickReport,
    state::{Belongings, Body, FigureId, FigureState, Place, Vitals},
};
use keeper::keeper::{Keeper, Settings};
use tempfile::TempDir;

pub struct World {
    pub keeper: Keeper,
    pub directory: TempDir,
}

pub struct Level {
    pub seat: Seat,
    pub ground: Vec<GroundItem>,
    sequence: u64,
}

impl World {
    pub fn new(death_rules: DeathRules) -> Self {
        let directory = tempfile::tempdir().unwrap();
        Self {
            keeper: open(&directory, death_rules),
            directory,
        }
    }

    pub fn reopen(&mut self) {
        self.keeper = open(&self.directory, DeathRules::default());
    }

    pub fn start(&mut self, level: &str) -> Level {
        let request = Request::LevelStarted {
            level: level.to_owned(),
        };
        let Response::Started { session, ground } = self.keeper.handle(&request) else {
            panic!("level {level} did not start");
        };
        Level {
            seat: Seat {
                level: level.to_owned(),
                session,
            },
            ground,
            sequence: 0,
        }
    }

    pub fn act(&mut self, level: &Level, action: Action) -> Response {
        self.keeper.handle(&Request::Act {
            seat: level.seat.clone(),
            action,
        })
    }

    pub fn enter(&mut self, level: &Level, account: &str) -> Response {
        self.act(
            level,
            Action::Enter {
                account: account.to_owned(),
                name: account.to_uppercase(),
            },
        )
    }

    pub fn save(
        &mut self,
        level: &mut Level,
        figures: Vec<FigureEntry>,
        ground: Vec<GroundItem>,
    ) -> Response {
        let checkpoint = Checkpoint {
            sequence: level.sequence + 1,
            figures,
            ground,
            spared: Vec::new(),
        };
        let response = self.act(level, Action::Save(Box::new(checkpoint)));
        if response == Response::Done {
            level.sequence += 1;
        }
        response
    }

    pub fn newcomer(&mut self, level: &mut Level, account: &str, items: &[&str]) -> FigureId {
        self.join(level, account, items, None)
    }

    pub fn newcomer_beside(
        &mut self,
        level: &mut Level,
        account: &str,
        other: FigureEntry,
    ) -> FigureId {
        self.join(level, account, &[], Some(other))
    }

    fn join(
        &mut self,
        level: &mut Level,
        account: &str,
        items: &[&str],
        other: Option<FigureEntry>,
    ) -> FigureId {
        let Response::Entered { figure, origin } = self.enter(level, account) else {
            panic!("{account} could not enter");
        };
        assert!(matches!(*origin, Origin::New(_)));
        let entries = [entry(figure, items, Fate::Stays)].into_iter().chain(other);
        let saved = self.save(level, entries.collect(), Vec::new());
        assert_eq!(saved, Response::Done);
        figure
    }
}

fn open(directory: &TempDir, death_rules: DeathRules) -> Keeper {
    let settings = Settings {
        start_level: "a".to_owned(),
        death_rules,
    };
    Keeper::open(&directory.path().join("figures.db"), settings).unwrap()
}

pub fn item(name: &str) -> Nbt {
    Nbt {
        root: 0,
        tags: vec![
            NbtTag::Compound(vec![("name".to_owned(), 1), ("seed".to_owned(), 2)]),
            NbtTag::String(name.to_owned()),
            NbtTag::Long(i64::MIN + 1),
        ],
    }
}

pub fn belongings(items: &[&str]) -> Belongings {
    Belongings {
        money: 5,
        inventory: (0..)
            .zip(items)
            .map(|(slot, name)| SlotItem {
                slot,
                item: item(name),
            })
            .collect(),
        storage: vec![SlotItem {
            slot: 0,
            item: item("stored"),
        }],
        ..Belongings::default()
    }
}

pub fn body(health: f32) -> Body {
    Body {
        place: Place::Gate {
            offset_x: 0.1,
            yaw: 12.3,
            pitch: -4.5,
        },
        vitals: Vitals {
            health,
            max_health: 20.0,
            absorption: 0.0,
            food: 17,
            saturation: 0.3,
            exhaustion: 1.1,
        },
        effects: Vec::new(),
    }
}

pub fn entry(figure: FigureId, items: &[&str], fate: Fate) -> FigureEntry {
    FigureEntry {
        figure,
        belongings: belongings(items),
        body: Some(body(13.0)),
        fate,
    }
}

pub fn travels(to: &str) -> Fate {
    Fate::Travels { to: to.to_owned() }
}

pub fn dies() -> Fate {
    Fate::Dies(DeathReport {
        cause: "von Husk erschlagen".to_owned(),
        killer: Some("Husk".to_owned()),
        disconnected: false,
        ping_ms: 20,
        ticks: TickReport {
            mean_ms: 50.0,
            longest_ms: 51.0,
            lagging: false,
        },
        hits: Vec::new(),
        place: (1.0, 64.0, 2.0),
    })
}

pub fn known(figure: FigureId, items: &[&str], health: f32) -> Response {
    Response::Entered {
        figure,
        origin: Box::new(Origin::Known(FigureState {
            belongings: belongings(items),
            body: body(health),
        })),
    }
}

pub fn on_ground(name: &str) -> GroundItem {
    GroundItem {
        key: name.to_owned(),
        x: 0.5,
        y: 64.0,
        z: 0.5,
        item: item(name),
    }
}
