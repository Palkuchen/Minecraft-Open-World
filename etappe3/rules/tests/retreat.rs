use combat_rules::{Tick, retreat::Retreat};

const START: Tick = 500;
const NEEDED: Tick = 80;

#[test]
fn leaving_takes_the_whole_time_at_the_exit() {
    let mut retreat = Retreat::new(START, NEEDED);
    retreat.update(START + NEEDED - 1, true);
    assert!(!retreat.is_done());
    retreat.update(START + NEEDED, true);
    assert!(retreat.is_done());
}

#[test]
fn stepping_aside_costs_only_the_time_away() {
    let mut retreat = Retreat::new(START, NEEDED);
    retreat.update(START + 60, true);
    retreat.update(START + 80, false);
    assert!((retreat.progress() - 0.5).abs() < f64::EPSILON);
    retreat.update(START + 120, true);
    assert!(retreat.is_done());
}

#[test]
fn nothing_gathers_away_from_the_exit() {
    let mut retreat = Retreat::new(START, NEEDED);
    retreat.update(START + 1000, false);
    retreat.update(START + 1000 + NEEDED - 1, true);
    assert!(!retreat.is_done());
}
