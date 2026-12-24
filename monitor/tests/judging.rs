use monitor::{
    health::problems,
    history::{History, Point},
    level_report::TickTimes,
    snapshot::{MachineState, ServiceState},
};

const SAMPLE_SECONDS: u64 = 5;

fn healthy_machine() -> MachineState {
    MachineState {
        cores: 4,
        cpu_share: 0.2,
        stolen_share: 0.0,
        memory_total_mib: 8000.0,
        memory_available_mib: 5000.0,
        disk_free_gib: 50.0,
    }
}

fn level(mean_ms: f64, p95_ms: f64) -> ServiceState {
    ServiceState {
        label: "Ebene A".to_owned(),
        is_level: true,
        is_running: true,
        answers: Some(true),
        ticks: Some(TickTimes {
            mean_ms,
            p95_ms,
            longest_ms: p95_ms,
        }),
        ..ServiceState::default()
    }
}

fn point(at: u64, tick: Option<f32>) -> Point {
    Point {
        at,
        players: None,
        cpu: vec![None],
        memory: vec![None],
        tick: vec![tick],
    }
}

#[test]
fn a_calm_server_has_no_problems() {
    assert!(problems(&healthy_machine(), &[level(6.5, 20.0)]).is_empty());
}

#[test]
fn every_failure_is_named() {
    let machine = healthy_machine();
    let stopped = ServiceState {
        is_running: false,
        ..level(1.0, 1.0)
    };
    let silent = ServiceState {
        answers: Some(false),
        ..level(1.0, 1.0)
    };
    let without_plugin = ServiceState {
        answers: None,
        ticks: None,
        ..level(1.0, 1.0)
    };
    for (service, expected) in [
        (stopped, "läuft nicht"),
        (silent, "antwortet nicht"),
        (without_plugin, "keine Tickzeiten"),
        (level(20.0, 51.0), "ruckelt"),
        (level(26.0, 40.0), "ausgelastet"),
    ] {
        let found = problems(&machine, &[service]);
        assert!(found.len() == 1 && found[0].contains(expected), "{found:?}");
    }
    let starting = ServiceState {
        is_starting: true,
        answers: None,
        ticks: None,
        ..level(1.0, 1.0)
    };
    assert!(problems(&machine, &[starting]).is_empty());
    let tight = MachineState {
        memory_available_mib: 700.0,
        disk_free_gib: 1.0,
        stolen_share: 0.2,
        ..machine
    };
    assert_eq!(problems(&tight, &[]).len(), 3);
}

#[test]
fn a_peak_stays_visible_in_the_day() {
    let mut history = History::new(SAMPLE_SECONDS);
    for (at, tick) in [
        (600, Some(5.0)),
        (605, Some(90.0)),
        (610, None),
        (660, Some(6.0)),
    ] {
        history.push(point(at, tick));
    }
    let day: Vec<_> = history.day_since(0).cloned().collect();
    assert_eq!(day, [point(600, Some(90.0)), point(660, Some(6.0))]);
    assert_eq!(history.hour_since(605).count(), 2);
}

#[test]
fn memory_stays_bounded() {
    let mut history = History::new(SAMPLE_SECONDS);
    let two_days = 2 * 24 * 60 * 60 / SAMPLE_SECONDS;
    for index in 0..two_days {
        history.push(point(index * SAMPLE_SECONDS, Some(1.0)));
    }
    assert_eq!(history.hour_since(0).count(), 720);
    assert_eq!(history.day_since(0).count(), 1440);
}
