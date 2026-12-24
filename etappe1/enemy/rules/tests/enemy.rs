use enemy_rules::{
    area::Point,
    enemy::{Action, Enemy, Profile, Target},
};

const PROFILE: Profile = Profile {
    sight: 16.0,
    reach: 5.0,
    radius: 3.0,
    half_height: 2.0,
    wind_up: 30,
    recovery: 40,
    path_interval: 10,
};
const ORIGIN: Point = Point::new(0.0, 64.0, 0.0);
const NEAR: Point = Point::new(4.0, 64.0, 0.0);

fn at(id: &'static str, position: Point) -> Target<&'static str> {
    Target { id, position }
}

fn announced(target: Point) -> Enemy {
    let mut enemy = Enemy::new(PROFILE);
    let action = enemy.update(0, ORIGIN, &[at("victim", target)]);
    assert!(matches!(action, Some(Action::Announce(area)) if area.center == target));
    enemy
}

fn victims(action: Option<Action<&'static str>>) -> Vec<&'static str> {
    match action {
        Some(Action::Strike { victims, .. }) => victims,
        other => panic!("expected a strike, got {other:?}"),
    }
}

#[test]
fn hits_whoever_stays() {
    let mut enemy = announced(NEAR);
    assert_eq!(
        victims(enemy.update(30, ORIGIN, &[at("victim", NEAR)])),
        ["victim"]
    );
}

#[test]
fn misses_whoever_leaves() {
    let mut enemy = announced(NEAR);
    let outside = Point::new(NEAR.x, NEAR.y, 3.01);
    assert!(victims(enemy.update(30, ORIGIN, &[at("victim", outside)])).is_empty());
}

#[test]
fn hits_whoever_walks_in() {
    let mut enemy = announced(NEAR);
    let targets = [at("victim", NEAR), at("late", Point::new(6.9, 64.0, 0.0))];
    assert_eq!(
        victims(enemy.update(30, ORIGIN, &targets)),
        ["victim", "late"]
    );
}

#[test]
fn jumping_does_not_help_but_another_floor_does() {
    let mut enemy = announced(NEAR);
    let jumping = Point::new(NEAR.x, NEAR.y + 1.25, NEAR.z);
    let upstairs = Point::new(NEAR.x, NEAR.y + 4.0, NEAR.z);
    let targets = [at("jumping", jumping), at("upstairs", upstairs)];
    assert_eq!(victims(enemy.update(30, ORIGIN, &targets)), ["jumping"]);
}

#[test]
fn strikes_once_and_only_after_the_full_warning() {
    let mut enemy = announced(NEAR);
    let targets = [at("victim", NEAR)];
    assert!((1..30).all(|now| enemy.update(now, ORIGIN, &targets).is_none()));
    assert!(matches!(
        enemy.update(30, ORIGIN, &targets),
        Some(Action::Strike { .. })
    ));
    assert!((31..=70).all(|now| enemy.update(now, ORIGIN, &targets).is_none()));
    assert!(matches!(
        enemy.update(71, ORIGIN, &targets),
        Some(Action::Announce(_))
    ));
}

#[test]
fn late_updates_do_not_stretch_the_warning() {
    let mut enemy = announced(NEAR);
    assert_eq!(
        victims(enemy.update(37, ORIGIN, &[at("victim", NEAR)])),
        ["victim"]
    );
}

#[test]
fn approaches_the_nearest_target_in_sight() {
    let mut enemy = Enemy::new(PROFILE);
    let near = Point::new(10.0, 64.0, 0.0);
    let targets = [at("far", Point::new(15.0, 64.0, 0.0)), at("near", near)];
    assert_eq!(
        enemy.update(0, ORIGIN, &targets),
        Some(Action::Approach(near))
    );
    assert_eq!(enemy.update(1, ORIGIN, &targets), None);
    assert_eq!(
        enemy.update(10, ORIGIN, &targets),
        Some(Action::Approach(near))
    );
}

#[test]
fn ignores_targets_out_of_sight() {
    let mut enemy = Enemy::new(PROFILE);
    assert_eq!(
        enemy.update(0, ORIGIN, &[at("far", Point::new(17.0, 64.0, 0.0))]),
        None
    );
}
