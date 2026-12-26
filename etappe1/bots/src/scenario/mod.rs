mod access;
mod arena;
mod battlefield;
mod boss;
mod combat;
mod duel;
mod enemy;
mod enemy_stage;
mod guests;
mod journey;
mod load;
mod place;
mod portal;
mod raid;
mod remains;
mod room;
mod shift_plan;

use std::path::PathBuf;

use eyre::{Result, bail};

use crate::report::Report;

pub struct ScenarioOptions {
    pub pumpkin: PathBuf,
    pub plugin: PathBuf,
    pub combat_plugin: PathBuf,
    pub run_dir: PathBuf,
    /** Where a server that is already running keeps its files. */
    pub runtime: PathBuf,
    pub address: String,
    pub name: String,
    pub bots: usize,
    /** Only this group size in the boss scenario, all of them if it is missing. */
    pub group: Option<usize>,
    pub mobs: usize,
    pub seconds: u64,
    pub rounds: usize,
    pub swap_seconds: u64,
    pub arena: Option<PathBuf>,
}

impl Default for ScenarioOptions {
    fn default() -> Self {
        Self {
            pumpkin: PathBuf::from("pumpkin"),
            plugin: PathBuf::from("../enemy/plugin/target/wasm32-wasip3/release/enemy_plugin.wasm"),
            combat_plugin: PathBuf::from(
                "../../etappe3/plugin/target/wasm32-wasip3/release/combat_plugin.wasm",
            ),
            run_dir: PathBuf::from("run"),
            runtime: PathBuf::from("../../.runtime/testserver"),
            address: "127.0.0.1:25565".to_owned(),
            name: "Camera".to_owned(),
            bots: 20,
            group: None,
            mobs: 100,
            seconds: 120,
            rounds: 10,
            swap_seconds: 300,
            arena: None,
        }
    }
}

pub async fn run(name: &str, options: &ScenarioOptions) -> Result<Report> {
    match name {
        "access" => access::run(options).await,
        "combat" => combat::run(options).await,
        "boss" => boss::run(options).await,
        "duel" => duel::run(options).await,
        "weapons" => duel::weapons::run(options).await,
        "foes" => duel::foes::run(options).await,
        "enemy" => enemy::run(options).await,
        "enemy-stage" => enemy_stage::run(options).await,
        "remains" => remains::run(options).await,
        "room" => room::run(options).await,
        "portal" => portal::run(options).await,
        "place" => place::run(options).await,
        "guests" => guests::run(options).await,
        "journey" => journey::run(options).await,
        "load" => load::run(options).await,
        "raid" => raid::run(options).await,
        _ => bail!("unknown scenario {name}"),
    }
}
