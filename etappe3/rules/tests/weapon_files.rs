use std::{fs, path::Path, sync::Arc};

use combat_rules::{
    Tick,
    fighter::{FIRST_FIGHTER, Fighter, Strike, Weapon},
};

const LONG_FIGHT: Tick = 2000;
/// No weapon may be this much better than another at simply standing and striking.
const LARGEST_ADVANTAGE: f32 = 1.3;

fn weapons() -> Vec<Weapon> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../weapons");
    let mut weapons: Vec<Weapon> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            Weapon::parse(&text).unwrap_or_else(|error| panic!("{path:?}: {error}"))
        })
        .collect();
    weapons.sort_by(|a, b| a.reach.total_cmp(&b.reach));
    weapons
}

fn damage_per_tick(weapon: &Weapon) -> f32 {
    let mut fighter = Fighter::new(FIRST_FIGHTER, Arc::new(weapon.clone()));
    let pause = usize::try_from(weapon.recovery).unwrap();
    let total: f32 = (0..LONG_FIGHT)
        .step_by(pause)
        .map(|now| match fighter.strike(now) {
            Strike::Lands { damage, .. } => damage,
            Strike::TooEarly => panic!("{} struck in rhythm", weapon.name),
        })
        .sum();
    total / LONG_FIGHT as f32
}

#[test]
fn every_weapon_file_is_valid() {
    assert_eq!(weapons().len(), 3);
}

#[test]
fn a_longer_reach_costs_damage_speed_and_stamina() {
    for pair in weapons().windows(2) {
        let [near, far] = pair else { unreachable!() };
        assert!(near.reach < far.reach);
        assert!(near.recovery < far.recovery);
        assert!(near.dodge_cost < far.dodge_cost);
        assert!(damage_per_tick(near) > damage_per_tick(far));
    }
}

#[test]
fn no_weapon_is_far_ahead_of_the_others() {
    let mut damages: Vec<f32> = weapons().iter().map(damage_per_tick).collect();
    damages.sort_by(f32::total_cmp);
    assert!(damages[2] / damages[0] < LARGEST_ADVANTAGE, "{damages:?}");
}

#[test]
fn the_last_step_is_the_strongest() {
    for weapon in weapons() {
        let (last, earlier) = weapon.steps.split_last().unwrap();
        assert!(earlier.iter().all(|step| step.damage < last.damage));
    }
}

#[test]
fn broken_weapons_are_refused() {
    let text = |recovery: Tick, steps: &str| {
        format!(
            "name = \"\"\nlook = \"\"\nhint = \"\"\nreach = 3.0\nrecovery = {recovery}\n\
             chain_window = 5\ndodge_cost = 30.0\npitch = 1.0\nsteps = [{steps}]"
        )
    };
    assert!(Weapon::parse(&text(10, "{ damage = 1.0, knockback = 0.0 }")).is_ok());
    assert!(Weapon::parse(&text(0, "{ damage = 1.0, knockback = 0.0 }")).is_err());
    assert!(Weapon::parse(&text(10, "")).is_err());
    assert!(Weapon::parse(&text(10, "{ damage = 0.0, knockback = 0.0 }")).is_err());
}
