use std::time::Duration;

use figures::{
    custody::Custody,
    death::{DeathRules, Loss},
    rules::{
        combat::{CombatLog, CombatRules, HitTaken},
        lag::{LagRules, TickReport, TickWatch},
    },
    state::Belongings,
};

fn report_after(ticks_ms: impl IntoIterator<Item = u64>) -> TickReport {
    let mut watch = TickWatch::new(LagRules::default());
    let mut now = Duration::from_secs(60);
    watch.tick_started(now);
    for tick in ticks_ms {
        now += Duration::from_millis(tick);
        watch.tick_started(now);
    }
    watch.report(now)
}

#[test]
fn normal_ticks_are_fair() {
    assert!(!report_after([50; 200]).lagging);
}

#[test]
fn the_limit_lies_at_a_mean_of_100_ms() {
    assert!(!report_after([99; 100]).lagging);
    assert!(report_after([102; 100]).lagging);
}

#[test]
fn lag_is_forgotten_after_the_window() {
    let slow = [400; 20];
    assert!(report_after(slow.into_iter().chain([50; 10])).lagging);
    assert!(!report_after(slow.into_iter().chain([50; 101])).lagging);
}

#[test]
fn one_freeze_counts_even_if_the_server_catches_up() {
    let caught_up = report_after([50; 50].into_iter().chain([1100]).chain([5; 60]));
    assert!(caught_up.mean_ms < 100.0);
    assert!(caught_up.lagging);
}

#[test]
fn a_freeze_that_is_still_running_counts() {
    let mut watch = TickWatch::new(LagRules::default());
    for tick in 0..100 {
        watch.tick_started(Duration::from_millis(tick * 50));
    }
    assert!(!watch.report(Duration::from_millis(5000)).lagging);
    assert!(watch.report(Duration::from_millis(6100)).lagging);
}

fn hit(tick: u64) -> HitTaken {
    HitTaken {
        tick,
        damage: 3.0,
        health_before: 10.0,
        kind: "MobAttack".to_owned(),
        attacker: Some("Husk".to_owned()),
    }
}

#[test]
fn a_fight_ends_ten_seconds_after_the_last_hit() {
    let rules = CombatRules::default();
    let mut log = CombatLog::default();
    assert!(!log.is_fighting(5, rules));
    log.hit_taken(hit(100));
    assert!(log.is_fighting(299, rules));
    assert!(!log.is_fighting(300, rules));
    log.hit_given(300);
    assert!(log.is_fighting(301, rules));
}

#[test]
fn only_the_last_ten_hits_are_kept() {
    let mut log = CombatLog::default();
    (0..25).for_each(|tick| log.hit_taken(hit(tick)));
    let hits = log.hits_before(24);
    assert_eq!(hits.len(), 10);
    assert_eq!(hits[0].seconds_before_death, 0.45);
}

#[test]
fn what_is_inherited_is_not_lost_as_well() {
    let belongings = Belongings {
        money: 7,
        ..Belongings::default()
    };
    let (lost, heritage) = DeathRules::default().settle(belongings.clone());
    assert_eq!((lost.money, heritage.money), (7, 0));
    let rules = DeathRules {
        money: Loss::Kept,
        ..DeathRules::default()
    };
    let (lost, heritage) = rules.settle(belongings);
    assert_eq!((lost.money, heritage.money), (0, 7));
}

#[test]
fn a_travelling_figure_is_accepted_by_both_ends_but_nobody_else() {
    let custody = Custody::Online {
        level: "a".to_owned(),
    };
    assert!(custody.enter("b").is_err());
    let custody = custody.travel("a", "b").unwrap();
    assert!(custody.enter("a").is_ok());
    assert!(custody.enter("b").is_ok());
    assert!(custody.enter("c").is_err());
    assert!(custody.travel("a", "b").is_err());
    assert!(custody.enter("b").unwrap().turn_back("a").is_err());
}
