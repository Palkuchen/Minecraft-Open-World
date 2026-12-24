use std::{
    env,
    error::Error,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::Duration,
};

use monitor::{
    config::Config,
    history::{History, Point},
    sampler::Sampler,
    web::{self, State},
};

const USAGE: &str = "usage: monitor CONFIG RUNTIME_DIR";

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1).map(PathBuf::from);
    let (Some(config), Some(runtime)) = (arguments.next(), arguments.next()) else {
        return Err(USAGE.into());
    };
    let config = Config::read(&config)?;
    let server = web::listen(config.bind)?;
    let pause = Duration::from_secs(config.sample_seconds);
    let mut history = History::new(config.sample_seconds);
    println!("the page is on http://{}", config.bind);

    let mut sampler = Sampler::new(config, runtime)?;
    let latest = sampler.sample()?;
    history.push(Point::from(&latest));
    let state = Arc::new(Mutex::new(State { latest, history }));
    let shared = Arc::clone(&state);
    thread::spawn(move || keep_sampling(&mut sampler, &shared, pause));
    web::serve(&server, &state);
    Ok(())
}

fn keep_sampling(sampler: &mut Sampler, state: &Mutex<State>, pause: Duration) {
    loop {
        thread::sleep(pause);
        match sampler.sample() {
            Ok(snapshot) => {
                let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                state.history.push(Point::from(&snapshot));
                state.latest = snapshot;
            }
            Err(error) => eprintln!("no sample: {error}"),
        }
    }
}
