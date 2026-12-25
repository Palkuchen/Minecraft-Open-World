use std::sync::Arc;

use combat_rules::{
    Tick,
    enemy::{Action, Description, Enemy, Group, GroupScaling, Marks, Senses, Target},
    geometry::Point,
};

const HOME: Point = Point::new(0.5, 64.0, 0.5);
const TOLERANCE: Tick = 2;
const TEST_ENEMY: &str = r#"
name = "Test"
body = "husk"
health = 10.0
speed = 1.0
sight = 20.0
leash = 15.0
firmness = 0.25
prowl = { breather = 4, distance = 3.0, pace = 0.5 }

[[phases]]
from_health = 1.0

[[phases.attacks]]
name = "near"
shape = { kind = "cone", length = 4.0, degrees = 90.0 }
aim = "from_enemy"
nearest = 0.0
furthest = 3.0
wind_up = 20
recovery = 10
damage = 5.0
knockback = 0.5
warning_sound = ""
strike_sound = ""

[[phases.attacks]]
name = "marks"
shape = { kind = "circle", radius = 2.0 }
aim = "at_target"
nearest = 0.0
furthest = 8.0
wind_up = 20
recovery = 10
damage = 5.0
knockback = 0.5
marks = { players_per_extra_mark = 2 }
warning_sound = ""
strike_sound = ""

[[phases]]
from_health = 0.5

[[phases.attacks]]
name = "angry"
shape = { kind = "circle", radius = 3.0 }
aim = "at_target"
nearest = 0.0
furthest = 8.0
wind_up = 20
recovery = 10
damage = 5.0
knockback = 0.5
warning_sound = ""
strike_sound = ""
"#;

struct Stage {
    enemy: Enemy<usize>,
    now: Tick,
    health: f64,
    players: Vec<Point>,
}

impl Stage {
    fn new(players: &[(f64, f64)]) -> Self {
        let description = Arc::new(Description::parse(TEST_ENEMY).unwrap());
        Self {
            enemy: Enemy::new(description),
            now: 100,
            health: 1.0,
            players: players.iter().map(|(x, z)| near(*x, *z)).collect(),
        }
    }

    fn step(&mut self) -> Option<Action<usize>> {
        let targets: Vec<_> = self
            .players
            .iter()
            .enumerate()
            .map(|(id, position)| Target {
                id,
                position: *position,
            })
            .collect();
        let action = self.enemy.update(
            self.now,
            &Senses {
                position: HOME,
                health: self.health,
                targets: &targets,
            },
        );
        self.now += 1;
        action
    }

    fn next_action(&mut self) -> Action<usize> {
        (0..200).find_map(|_| self.step()).expect("an action")
    }

    /// Runs until the next strike and returns its name and its tick.
    fn strike(&mut self) -> (String, Tick) {
        loop {
            if let Action::Strike { attack, .. } = self.next_action() {
                return (attack.name, self.now - 1);
            }
        }
    }

    fn victims(&mut self) -> Vec<usize> {
        for _ in 0..TOLERANCE {
            if let Some(Action::Hit { victims, .. }) = self.step() {
                return victims;
            }
        }
        Vec::new()
    }
}

fn near(x: f64, z: f64) -> Point {
    Point::new(HOME.x + x, HOME.y, HOME.z + z)
}

#[test]
fn the_strike_keeps_the_announced_time_and_place() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    let Action::Announce {
        attack,
        areas,
        strike_at,
    } = stage.next_action()
    else {
        panic!("no announcement");
    };
    let announced_at = stage.now - 1;
    assert_eq!(strike_at - announced_at, attack.wind_up);
    stage.players[0] = near(0.0, -2.0);
    let Action::Strike { areas: struck, .. } = stage.next_action() else {
        panic!("no strike");
    };
    assert_eq!((stage.now - 1, struck), (strike_at, areas));
    assert!(stage.victims().is_empty());
}

#[test]
fn whoever_stays_is_hit() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    stage.strike();
    assert_eq!(stage.victims(), [0]);
}

#[test]
fn leaving_or_entering_at_the_last_moment_is_not_punished() {
    let mut leaves = Stage::new(&[(0.0, 2.0)]);
    leaves.strike();
    leaves.players[0] = near(0.0, -2.0);
    assert!(leaves.victims().is_empty());

    let mut enters = Stage::new(&[(0.0, 2.0)]);
    enters.next_action();
    enters.players[0] = near(0.0, -2.0);
    enters.strike();
    enters.players[0] = near(0.0, 2.0);
    assert!(enters.victims().is_empty());
}

#[test]
fn attacks_take_turns_and_skip_what_is_out_of_range() {
    let mut close = Stage::new(&[(0.0, 2.0)]);
    let names: Vec<_> = (0..3).map(|_| close.strike().0).collect();
    assert_eq!(names, ["near", "marks", "near"]);
    let mut far = Stage::new(&[(0.0, 6.0)]);
    let names: Vec<_> = (0..2).map(|_| far.strike().0).collect();
    assert_eq!(names, ["marks", "marks"]);
}

#[test]
fn larger_groups_get_more_marks_but_everybody_is_hit_once() {
    let mut stage = Stage::new(&[(0.0, 4.0), (0.5, 4.5), (0.0, 5.0)]);
    let Action::Announce { areas, .. } = stage.next_action() else {
        panic!("no announcement");
    };
    assert_eq!(areas.len(), 2);
    stage.strike();
    assert_eq!(stage.victims(), [0, 1, 2]);
    let marks = Marks {
        players_per_extra_mark: 2,
        at_least: 0,
    };
    assert_eq!(
        [1, 2, 3, 8].map(|players| marks.count(players)),
        [1, 1, 2, 4]
    );
    assert_eq!(Marks::default().count(8), 1);
    let at_least_two = Marks {
        at_least: 2,
        ..marks
    };
    assert_eq!(
        [1, 2, 3, 8].map(|players| at_least_two.count(players)),
        [1, 2, 2, 4]
    );
}

#[test]
fn the_phase_changes_after_the_running_attack_and_never_back() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    stage.next_action();
    stage.health = 0.4;
    assert_eq!(stage.strike().0, "near");
    stage.victims();
    let after_attack = std::iter::repeat_with(|| stage.next_action())
        .find(|action| !matches!(action, Action::Prowl { .. }));
    assert!(matches!(after_attack, Some(Action::ChangePhase(1))));
    stage.health = 0.9;
    assert_eq!(stage.strike().0, "angry");
    assert_eq!(stage.strike().0, "angry");
}

#[test]
fn an_enemy_does_not_leave_its_place_and_starts_over() {
    let mut stage = Stage::new(&[(0.0, 14.0)]);
    assert!(matches!(stage.next_action(), Action::Approach(_)));
    stage.players[0] = near(0.0, 16.0);
    assert!(matches!(stage.next_action(), Action::GiveUp));
    assert!((0..100).all(|_| stage.step().is_none()));
}

#[test]
fn a_target_that_leaves_during_the_warning_causes_no_trouble() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    stage.next_action();
    stage.players.clear();
    assert_eq!(stage.strike().0, "near");
    assert!(stage.victims().is_empty());
    assert!(matches!(stage.next_action(), Action::GiveUp));
}

#[test]
fn boss_health_follows_the_group() {
    let scaling = GroupScaling {
        players: 2,
        health_per_extra_player: 0.4,
    };
    let health = |players| Group::new(scaling, 100.0, players).full_health().round();
    assert_eq!([1, 2, 4, 8].map(health), [100.0, 100.0, 180.0, 340.0]);
}

#[test]
fn a_dropout_lowers_the_health_but_not_its_share() {
    let scaling = GroupScaling {
        players: 2,
        health_per_extra_player: 0.4,
    };
    let mut group = Group::new(scaling, 100.0, 4);
    assert!((group.shrink_to(2, 90.0) - 50.0).abs() < 1e-9);
    assert_eq!(group.full_health(), 100.0);
    assert_eq!(group.shrink_to(4, 50.0), 50.0);
    assert_eq!((group.players(), group.shrink_to(0, 50.0)), (2, 50.0));
}

#[test]
fn unfair_or_broken_descriptions_are_refused() {
    let broken = [
        ("wind_up = 20", "wind_up = 17"),
        ("from_health = 0.5", "from_health = 1.0"),
        ("radius = 2.0", "radius = 0.0"),
        ("furthest = 3.0", "furthest = 0.0"),
        ("aim = \"from_enemy\"", "aim = \"at_target\""),
        ("health = 10.0", "health = 0.0"),
        ("firmness = 0.25", "firmness = 1.5"),
        ("pace = 0.5", "pace = 0.0"),
        ("name = \"Test\"", "name = \"Test\"\ntypo = 1"),
    ];
    for (right, wrong) in broken {
        let text = TEST_ENEMY.replacen(right, wrong, 1);
        assert_ne!(text, TEST_ENEMY, "{right} is missing");
        assert!(Description::parse(&text).is_err(), "{wrong} was accepted");
    }
}

#[test]
fn between_attacks_it_rests_and_then_circles_around_the_target() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    stage.strike();
    stage.victims();
    let struck = stage.now - 1;
    let Action::Prowl { goal, watched, .. } = stage.next_action() else {
        panic!("it stands still");
    };
    assert_eq!(stage.now - 1 - struck, 4);
    assert_eq!(watched, stage.players[0]);
    assert!((goal.horizontal_distance(watched) - 3.0).abs() < 1e-9);
    assert!(goal.horizontal_distance(HOME) > 1.0);
}

#[test]
fn it_circles_to_the_other_side_after_the_next_attack() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    let mut side = || {
        loop {
            if let Action::Prowl { goal, .. } = stage.next_action() {
                stage.strike();
                return (goal.x - HOME.x).signum();
            }
        }
    };
    assert_eq!(side() * side(), -1.0);
}

#[test]
fn circling_does_not_delay_the_next_attack() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    let (_, first) = stage.strike();
    let (_, second) = stage.strike();
    let (wind_up, recovery) = (20, 10);
    assert_eq!(second - first, TOLERANCE + recovery + 1 + wind_up);
}

#[test]
fn pushes_move_it_only_outside_of_a_warning() {
    let mut stage = Stage::new(&[(0.0, 2.0)]);
    assert_eq!(stage.enemy.push_share(), 0.75);
    stage.next_action();
    assert_eq!(stage.enemy.push_share(), 0.0);
    stage.strike();
    stage.victims();
    assert_eq!(stage.enemy.push_share(), 0.75);
}
