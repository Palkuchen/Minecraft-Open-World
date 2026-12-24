mod common;

use common::{World, belongings, dies, entry, known, on_ground, travels};
use figures::{
    checkpoint::{Checkpoint, Fate},
    death::{DeathRules, Heritage, Loss},
    protocol::{Action, Origin, Refusal, Response},
};

fn world() -> World {
    World::new(DeathRules::default())
}

#[test]
fn the_target_level_receives_exactly_what_was_handed_over() {
    let mut world = world();
    let (mut a, b) = (world.start("a"), world.start("b"));
    let figure = world.newcomer(&mut a, "kim", &["sword"]);
    let leaving = entry(figure, &["sword", "bread"], travels("b"));
    assert_eq!(world.save(&mut a, vec![leaving], vec![]), Response::Done);
    assert_eq!(
        world.enter(&b, "kim"),
        known(figure, &["sword", "bread"], 13.0)
    );
}

#[test]
fn only_one_level_may_change_a_figure() {
    let mut world = world();
    let (mut a, mut b) = (world.start("a"), world.start("b"));
    let figure = world.newcomer(&mut a, "kim", &["sword"]);
    let on_a = Response::Elsewhere {
        level: "a".to_owned(),
    };
    assert_eq!(world.enter(&b, "kim"), on_a);
    let foreign = world.save(&mut b, vec![entry(figure, &[], Fate::Stays)], vec![]);
    assert!(matches!(foreign, Response::Refused(Refusal::Custody(_))));
    world.save(
        &mut a,
        vec![entry(figure, &["sword"], travels("b"))],
        vec![],
    );
    let late = world.save(&mut a, vec![entry(figure, &[], Fate::Stays)], vec![]);
    assert!(matches!(late, Response::Refused(Refusal::Custody(_))));
}

#[test]
fn turning_back_and_arriving_cannot_both_win() {
    let mut world = world();
    let (mut a, b) = (world.start("a"), world.start("b"));
    let figure = world.newcomer(&mut a, "kim", &[]);
    world.save(&mut a, vec![entry(figure, &[], travels("b"))], vec![]);
    assert_eq!(world.act(&a, Action::TurnBack { figure }), Response::Done);
    assert!(matches!(world.enter(&b, "kim"), Response::Elsewhere { .. }));
    world.save(&mut a, vec![entry(figure, &[], travels("b"))], vec![]);
    world.enter(&b, "kim");
    let refused = world.act(&a, Action::TurnBack { figure });
    assert!(matches!(refused, Response::Refused(_)));
}

#[test]
fn a_checkpoint_counts_completely_or_not_at_all() {
    let mut world = world();
    let mut a = world.start("a");
    let kim = world.newcomer(&mut a, "kim", &["ring"]);
    let unknown = kim + 1000;
    let entries = vec![
        entry(kim, &[], Fate::Stays),
        entry(unknown, &["ring"], Fate::Stays),
    ];
    let refused = world.save(&mut a, entries, vec![on_ground("bread")]);
    assert_eq!(refused, Response::Refused(Refusal::UnknownFigure));
    let a = world.start("a");
    assert_eq!(a.ground, vec![]);
    assert_eq!(world.enter(&a, "kim"), known(kim, &["ring"], 13.0));
}

#[test]
fn a_restarted_level_gets_its_ground_and_frees_its_figures() {
    let mut world = world();
    let mut a = world.start("a");
    let figure = world.newcomer(&mut a, "kim", &["ring"]);
    let ground = vec![on_ground("bread")];
    world.save(
        &mut a,
        vec![entry(figure, &["ring"], Fate::Stays)],
        ground.clone(),
    );
    world.reopen();
    let again = world.start("a");
    assert_eq!(again.ground, ground);
    assert_eq!(world.enter(&again, "kim"), known(figure, &["ring"], 13.0));
    let ghost = world.save(&mut a, vec![], vec![]);
    assert_eq!(ghost, Response::Refused(Refusal::OldSession));
}

#[test]
fn the_same_checkpoint_twice_changes_nothing() {
    let mut world = world();
    let mut a = world.start("a");
    let figure = world.newcomer(&mut a, "kim", &[]);
    let checkpoint = Checkpoint {
        sequence: 2,
        figures: vec![entry(figure, &[], travels("b"))],
        ground: vec![],
        spared: vec![],
    };
    for _ in 0..2 {
        let save = Action::Save(Box::new(checkpoint.clone()));
        assert_eq!(world.act(&a, save), Response::Done);
    }
    let gap = Checkpoint {
        sequence: 4,
        ..checkpoint
    };
    let refused = world.act(&a, Action::Save(Box::new(gap)));
    assert!(matches!(
        refused,
        Response::Refused(Refusal::WrongSequence { .. })
    ));
}

#[test]
fn a_fighting_figure_keeps_its_last_safe_body() {
    let mut world = world();
    let mut a = world.start("a");
    let figure = world.newcomer(&mut a, "kim", &["ring"]);
    let mut fighting = entry(figure, &["ring", "loot"], Fate::Stays);
    fighting.body = None;
    assert_eq!(world.save(&mut a, vec![fighting], vec![]), Response::Done);
    let a = world.start("a");
    assert_eq!(
        world.enter(&a, "kim"),
        known(figure, &["ring", "loot"], 13.0)
    );
}

#[test]
fn death_ends_the_figure_and_the_account_starts_a_new_one_on_the_first_level() {
    let mut world = world();
    let (mut a, mut b) = (world.start("a"), world.start("b"));
    let figure = world.newcomer(&mut a, "kim", &["ring"]);
    world.save(&mut a, vec![entry(figure, &["ring"], travels("b"))], vec![]);
    world.enter(&b, "kim");
    let died = world.save(&mut b, vec![entry(figure, &["ring"], dies())], vec![]);
    assert_eq!(died, Response::Done);
    let to_start = Response::Elsewhere {
        level: "a".to_owned(),
    };
    assert_eq!(world.enter(&b, "kim"), to_start);
    let Response::Entered {
        figure: next,
        origin,
    } = world.enter(&a, "kim")
    else {
        panic!("no new figure");
    };
    assert_ne!(next, figure);
    assert_eq!(*origin, Origin::New(Heritage::default()));
}

#[test]
fn storage_can_be_inherited_and_is_not_lost_by_a_crash() {
    let mut world = World::new(DeathRules {
        storage: Loss::Kept,
        ..DeathRules::default()
    });
    let mut a = world.start("a");
    let figure = world.newcomer(&mut a, "kim", &["ring"]);
    world.save(&mut a, vec![entry(figure, &["ring"], dies())], vec![]);
    let heritage = Heritage {
        money: 0,
        storage: belongings(&[]).storage,
    };
    for _ in 0..2 {
        a = world.start("a");
        let Response::Entered { figure, origin } = world.enter(&a, "kim") else {
            panic!("no new figure");
        };
        assert_eq!(*origin, Origin::New(heritage.clone()));
        if a.seat.session == 3 {
            world.save(&mut a, vec![entry(figure, &[], dies())], vec![]);
        }
    }
}
