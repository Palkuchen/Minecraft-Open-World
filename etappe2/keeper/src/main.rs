use std::{env, error::Error, net::TcpListener, path::PathBuf};

use figures::death::{DeathRules, Loss};
use keeper::{
    keeper::{Keeper, Settings},
    server::serve,
};

const DEFAULT_ADDRESS: &str = "127.0.0.1:25610";
const DEFAULT_DATABASE: &str = "figures.db";
const DEFAULT_START_LEVEL: &str = "level-a";

fn main() -> Result<(), Box<dyn Error>> {
    let address = variable("KEEPER_ADDRESS", DEFAULT_ADDRESS);
    let database = PathBuf::from(variable("KEEPER_DATABASE", DEFAULT_DATABASE));
    let settings = Settings {
        start_level: variable("START_LEVEL", DEFAULT_START_LEVEL),
        death_rules: DeathRules {
            money: loss("KEEP_MONEY_ON_DEATH"),
            storage: loss("KEEP_STORAGE_ON_DEATH"),
        },
    };
    let keeper = Keeper::open(&database, settings)?;
    let listener = TcpListener::bind(&address)?;
    println!("keeper listens on {address}");
    serve(&listener, keeper)?;
    Ok(())
}

fn variable(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

fn loss(name: &str) -> Loss {
    if variable(name, "false") == "true" {
        Loss::Kept
    } else {
        Loss::Lost
    }
}
