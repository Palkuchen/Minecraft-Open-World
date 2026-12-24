use std::sync::Arc;

use combat_rules::{
    Tick,
    fighter::{
        ComboStep, Defence, Dodge, FIRST_FIGHTER, Fighter, MoveKeys, Strike, SurgeOutcome, Weapon,
    },
};

const START: Tick = 1000;
const RHYTHM: Tick = 12;
const CHAIN_WINDOW: Tick = 14;
const TOLERANCE: Tick = FIRST_FIGHTER.early_tolerance;
const DASHES: Dodge = Dodge::Dashes(FIRST_FIGHTER.dash);

fn fighter() -> Fighter {
    Fighter::new(FIRST_FIGHTER, weapon(&[5.0, 6.0, 10.0], 35.0))
}

fn weapon(damages: &[f32], dodge_cost: f64) -> Arc<Weapon> {
    let step = |damage: &f32| ComboStep {
        damage: *damage,
        knockback: 1.0,
    };
    Arc::new(Weapon {
        name: "Test".into(),
        look: "stick".into(),
        hint: String::new(),
        reach: 3.0,
        recovery: RHYTHM,
        chain_window: CHAIN_WINDOW,
        dodge_cost,
        pitch: 1.0,
        steps: damages.iter().map(step).collect(),
    })
}

fn landed(strike: Strike) -> (usize, f32) {
    match strike {
        Strike::Lands { step, damage, .. } => (step, damage),
        Strike::TooEarly => panic!("the strike came too early"),
    }
}

#[test]
fn strikes_in_rhythm_run_through_the_combo_and_start_over() {
    let mut fighter = fighter();
    let strikes: Vec<_> = (0..4)
        .map(|index| landed(fighter.strike(START + index * RHYTHM)))
        .collect();
    assert_eq!(strikes, [(0, 5.0), (1, 6.0), (2, 10.0), (0, 5.0)]);
}

#[test]
fn only_the_last_step_is_a_finisher() {
    let mut fighter = fighter();
    let finishers: Vec<bool> = (0..3)
        .map(|index| {
            matches!(
                fighter.strike(START + index * RHYTHM),
                Strike::Lands { finisher: true, .. }
            )
        })
        .collect();
    assert_eq!(finishers, [false, false, true]);
}

#[test]
fn a_strike_too_early_does_nothing_and_breaks_the_combo() {
    let mut fighter = fighter();
    fighter.strike(START);
    let early = START + RHYTHM - TOLERANCE - 1;
    assert_eq!(fighter.strike(early), Strike::TooEarly);
    assert_eq!(landed(fighter.strike(START + RHYTHM)).0, 0);
}

#[test]
fn tolerated_early_strikes_never_speed_the_weapon_up() {
    let mut fighter = fighter();
    fighter.strike(START);
    let second = START + RHYTHM - TOLERANCE;
    assert_eq!(landed(fighter.strike(second)).0, 1);
    assert_eq!(
        fighter.strike(second + RHYTHM - TOLERANCE),
        Strike::TooEarly
    );
}

#[test]
fn frantic_clicking_is_weaker_than_keeping_the_rhythm() {
    let duration = 20 * RHYTHM;
    let damage_with_pause = |pause: Tick| -> f32 {
        let mut fighter = fighter();
        (0..duration)
            .step_by(usize::try_from(pause).unwrap())
            .map(|tick| match fighter.strike(START + tick) {
                Strike::Lands { damage, .. } => damage,
                Strike::TooEarly => 0.0,
            })
            .sum()
    };
    assert!(damage_with_pause(2) < 0.8 * damage_with_pause(RHYTHM));
}

#[test]
fn the_combo_waits_only_for_its_window() {
    let last_chance = START + RHYTHM + CHAIN_WINDOW;
    let mut in_time = fighter();
    in_time.strike(START);
    assert_eq!(landed(in_time.strike(last_chance)).0, 1);
    let mut too_late = fighter();
    too_late.strike(START);
    assert_eq!(landed(too_late.strike(last_chance + 1)).0, 0);
}

#[test]
fn a_miss_costs_time_but_keeps_the_combo() {
    let mut fighter = fighter();
    fighter.strike(START);
    fighter.miss(START + RHYTHM);
    assert_eq!(fighter.strike(START + RHYTHM + TOLERANCE), Strike::TooEarly);
    let mut patient = self::fighter();
    patient.strike(START);
    patient.miss(START + RHYTHM);
    assert_eq!(landed(patient.strike(START + 2 * RHYTHM)).0, 1);
}

#[test]
fn a_dodge_protects_for_a_short_time_only() {
    let mut fighter = fighter();
    assert_eq!(fighter.dodge(START), DASHES);
    let last = START + FIRST_FIGHTER.evade_time - 1;
    assert_eq!(fighter.defend(last), Defence::Evaded);
    assert_eq!(fighter.defend(last + 1), Defence::Hit);
}

#[test]
fn an_evaded_hit_strengthens_one_strike() {
    let mut fighter = fighter();
    fighter.dodge(START);
    fighter.defend(START + 1);
    assert!(fighter.status(START + 2).has_opening);
    assert_eq!(landed(fighter.strike(START + 2)).1, 7.5);
    assert_eq!(landed(fighter.strike(START + 2 + RHYTHM)).1, 6.0);
}

#[test]
fn the_opening_closes() {
    let mut fighter = fighter();
    fighter.dodge(START);
    fighter.defend(START);
    let closed = START + FIRST_FIGHTER.opening_time;
    assert_eq!(landed(fighter.strike(closed)).1, 5.0);
}

#[test]
fn one_dodge_pays_off_once_even_against_many_hits() {
    let mut fighter = fighter();
    fighter.dodge(START);
    fighter.defend(START + 1);
    let after_first = fighter.status(START + 1).stamina;
    fighter.defend(START + 1);
    assert_eq!(fighter.status(START + 1).stamina, after_first);
}

#[test]
fn stamina_ends_constant_dodging_and_returns_after_a_rest() {
    let mut fighter = fighter();
    let mut now = START;
    let mut dodges = 0;
    loop {
        match fighter.dodge(now) {
            Dodge::Dashes(_) => dodges += 1,
            Dodge::Exhausted => break,
            Dodge::OnCooldown => panic!("the cooldown was over"),
        }
        now += FIRST_FIGHTER.dodge_cooldown;
    }
    assert_eq!(dodges, 2);
    assert!(!fighter.status(now).can_dodge);
    assert_eq!(fighter.dodge(now + 100), DASHES);
}

#[test]
fn dodges_need_a_moment_in_between() {
    let mut fighter = fighter();
    fighter.dodge(START);
    let ready = START + FIRST_FIGHTER.dodge_cooldown;
    assert_eq!(fighter.dodge(ready - 1), Dodge::OnCooldown);
    assert_eq!(fighter.dodge(ready), DASHES);
}

#[test]
fn a_second_hit_right_after_the_first_is_spared() {
    let mut fighter = fighter();
    assert_eq!(fighter.defend(START), Defence::Hit);
    let mercy = FIRST_FIGHTER.mercy_time;
    assert_eq!(fighter.defend(START + mercy - 1), Defence::Spared);
    assert_eq!(fighter.defend(START + mercy), Defence::Hit);
}

#[test]
fn the_dash_follows_the_pressed_keys() {
    let south = 0.0;
    let close = |keys: MoveKeys, x: f64, z: f64| {
        let direction = keys.direction(south);
        (direction.x - x).abs() < 1e-9 && (direction.z - z).abs() < 1e-9
    };
    let none = MoveKeys::default();
    let left = MoveKeys { left: true, ..none };
    let forward = MoveKeys {
        forward: true,
        ..none
    };
    let diagonal = MoveKeys {
        left: true,
        ..forward
    };
    assert!(close(none, 0.0, -1.0));
    assert!(close(forward, 0.0, 1.0));
    assert!(close(left, 1.0, 0.0));
    assert!(close(diagonal, 0.5_f64.sqrt(), 0.5_f64.sqrt()));
}

#[test]
fn another_weapon_starts_its_own_combo_and_closes_the_opening() {
    let mut fighter = fighter();
    fighter.strike(START);
    fighter.dodge(START + 1);
    fighter.defend(START + 1);
    fighter.draw(START + 2, weapon(&[2.0, 3.0], 35.0));
    let ready = START + 2 + FIRST_FIGHTER.draw_time;
    assert_eq!(landed(fighter.strike(ready)), (0, 2.0));
    assert_eq!(landed(fighter.strike(ready + RHYTHM)), (1, 3.0));
}

#[test]
fn switching_weapons_never_saves_waiting_time() {
    let mut fighter = fighter();
    fighter.draw(START, weapon(&[2.0], 35.0));
    let drawn = START + FIRST_FIGHTER.draw_time;
    assert_eq!(fighter.strike(drawn - TOLERANCE - 1), Strike::TooEarly);
    fighter.strike(drawn);
    fighter.miss(drawn + RHYTHM);
    let ready = drawn + 2 * RHYTHM;
    fighter.draw(ready - FIRST_FIGHTER.draw_time - 5, weapon(&[2.0], 35.0));
    assert_eq!(fighter.strike(ready - TOLERANCE - 1), Strike::TooEarly);
}

#[test]
fn the_weapon_decides_what_a_dodge_costs() {
    let left_after_dodge = |cost: f64| {
        let mut fighter = Fighter::new(FIRST_FIGHTER, weapon(&[5.0], cost));
        fighter.dodge(START);
        fighter.status(START).stamina
    };
    assert_eq!(left_after_dodge(25.0), 0.75);
    assert_eq!(left_after_dodge(50.0), 0.5);
}

fn burst(outcome: SurgeOutcome) -> (f32, bool) {
    match outcome {
        SurgeOutcome::Bursts {
            surge,
            used_opening,
        } => (surge.damage, used_opening),
        other => panic!("no surge: {other:?}"),
    }
}

#[test]
fn a_surge_costs_stamina_and_has_to_wait() {
    let mut fighter = fighter();
    let surge = FIRST_FIGHTER.surge;
    assert_eq!(burst(fighter.surge(START)), (surge.damage, false));
    let left = 1.0 - surge.cost / FIRST_FIGHTER.stamina.max;
    assert!((fighter.status(START).stamina - left).abs() < 1e-9);
    let early = START + surge.cooldown - 1;
    assert_eq!(fighter.surge(early), SurgeOutcome::OnCooldown);
    burst(fighter.surge(START + surge.cooldown));
}

#[test]
fn two_dodges_leave_too_little_stamina_for_a_surge() {
    let mut fighter = fighter();
    assert_eq!(fighter.dodge(START), DASHES);
    let second = START + FIRST_FIGHTER.dodge_cooldown;
    assert_eq!(fighter.dodge(second), DASHES);
    assert_eq!(fighter.surge(second), SurgeOutcome::Exhausted);
    let rested = second + 100;
    burst(fighter.surge(rested));
}

#[test]
fn a_surge_uses_up_an_opening() {
    let mut fighter = fighter();
    fighter.dodge(START);
    assert_eq!(fighter.defend(START + 1), Defence::Evaded);
    let expected = FIRST_FIGHTER.surge.damage * FIRST_FIGHTER.opening_bonus;
    assert_eq!(burst(fighter.surge(START + 2)), (expected, true));
    assert!(!fighter.status(START + 2).has_opening);
}

#[test]
fn a_surge_continues_the_combo_but_delays_the_next_strike() {
    let mut fighter = fighter();
    let ready = START + RHYTHM;
    assert_eq!(landed(fighter.strike(START)).0, 0);
    burst(fighter.surge(ready));
    assert_eq!(fighter.clone().strike(ready), Strike::TooEarly);
    let next = ready + FIRST_FIGHTER.surge.recovery;
    assert_eq!(landed(fighter.strike(next)).0, 1);
}

#[test]
fn a_surge_never_shortens_the_wait_for_a_strike() {
    let mut fighter = fighter();
    fighter.strike(START);
    burst(fighter.surge(START));
    let too_early = START + FIRST_FIGHTER.surge.recovery;
    assert_eq!(fighter.strike(too_early), Strike::TooEarly);
}
