use std::{
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpListener},
    process, thread,
    time::{Duration, SystemTime},
};

use figures::{death::DeathReport, rules::lag::TickReport};
use monitor::{
    config::Config, deaths::FigureBook, error::MonitorError, level_report::LevelReport,
    machine::CpuTimes, ping::ask_proxy, process::ProcessReading,
};
use rusqlite::{Connection, params};

const KEEPER_SCHEMA: &str = include_str!("../../etappe2/keeper/src/schema.sql");

#[test]
fn the_shipped_config_is_valid_and_public_addresses_are_refused() {
    let text = include_str!("../config.toml");
    assert_eq!(Config::parse(text).unwrap().services.len(), 4);
    let public = text.replacen("127.0.0.1:25680", "0.0.0.0:25680", 1);
    let refused = Config::parse(&public);
    assert!(matches!(refused, Err(MonitorError::PublicAddress(_))));
}

#[test]
fn a_foreign_process_with_an_old_pid_is_not_the_service() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("proxy.pid");
    fs::write(&file, process::id().to_string()).unwrap();
    let reading = ProcessReading::of_service(folder.path(), "proxy").unwrap();
    assert!(reading.memory_mib > 0.0);

    let long_ago = SystemTime::now() - Duration::from_secs(3600);
    let old = fs::File::options().write(true).open(&file).unwrap();
    old.set_modified(long_ago).unwrap();
    assert!(ProcessReading::of_service(folder.path(), "proxy").is_none());
    assert!(ProcessReading::of_service(folder.path(), "level-a").is_none());
}

#[test]
fn tick_times_ignore_ticks_that_have_not_happened() {
    let mut tick_nanos: Vec<i64> = (1..=20).map(|millis| millis * 1_000_000).collect();
    tick_nanos.extend([0; 80]);
    let report = LevelReport {
        players: Vec::new(),
        tick_nanos,
    };
    let ticks = report.ticks().unwrap();
    assert_eq!(
        (ticks.mean_ms, ticks.p95_ms, ticks.longest_ms),
        (10.5, 19.0, 20.0)
    );
}

#[test]
fn stolen_time_is_not_our_own_work() {
    let before = CpuTimes::parse("cpu  100 0 0 100 0 0 0 0 0 0").unwrap();
    let after = CpuTimes::parse("cpu  130 0 0 150 0 0 0 20 0 0").unwrap();
    let share = after.share_since(before);
    assert_eq!((share.busy, share.stolen), (0.3, 0.2));
}

#[test]
fn deaths_come_from_the_database_of_the_keeper() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("figures.db");
    assert!(FigureBook::read(&file).is_err());
    let report = DeathReport {
        cause: "Wüstenzombie".to_owned(),
        killer: None,
        disconnected: false,
        ping_ms: 40,
        ticks: TickReport {
            mean_ms: 167.0,
            longest_ms: 300.0,
            lagging: true,
        },
        hits: Vec::new(),
        place: (0.0, 64.0, 0.0),
    };
    let keeper = Connection::open(&file).unwrap();
    keeper.pragma_update(None, "journal_mode", "WAL").unwrap();
    keeper.execute_batch(KEEPER_SCHEMA).unwrap();
    keeper
        .execute("INSERT INTO account (id, name) VALUES ('a', 'Mara')", [])
        .unwrap();
    keeper
        .execute("INSERT INTO figure (account, custody) VALUES ('a', '')", [])
        .unwrap();
    keeper
        .execute(
            "INSERT INTO death (figure, level, counted, report) VALUES (1, 'level-a', 0, ?1)",
            params![serde_json::to_string(&report).unwrap()],
        )
        .unwrap();

    let book = FigureBook::read(&file).unwrap();
    assert_eq!((book.living, book.deaths.len()), (1, 1));
    let death = &book.deaths[0];
    assert_eq!(
        (death.name.as_str(), death.cause.as_str()),
        ("Mara", "Wüstenzombie")
    );
    assert!(!death.counted);
}

fn proxy_that_answers(bytes: Vec<u8>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 64]);
        let _ = stream.write_all(&bytes);
    });
    address
}

#[test]
fn a_ping_reads_the_players_and_survives_nonsense() {
    let text = br#"{"players":{"online":7,"max":100}}"#;
    let mut packet = vec![text.len() as u8 + 2, 0, text.len() as u8];
    packet.extend_from_slice(text);
    assert_eq!(ask_proxy(proxy_that_answers(packet)).unwrap().players, 7);
    for nonsense in [
        vec![],
        vec![0xff; 5],
        vec![0xff, 0xff, 0xff, 0x7f],
        vec![3, 0, 9, 1],
    ] {
        assert!(ask_proxy(proxy_that_answers(nonsense)).is_err());
    }
}
