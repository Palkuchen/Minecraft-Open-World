use handover::{
    custody::{CustodyError, Owner},
    protocol::{Request, Response},
    snapshot::{Experience, Nbt, NbtTag, Place, SlotItem, Snapshot, Vitals},
    store::Store,
};
use tempfile::TempDir;

const FIGURE: &str = "00000000-0000-0000-0000-000000000001";

fn snapshot(health: f32) -> Box<Snapshot> {
    Box::new(Snapshot {
        place: Place::Gate {
            offset_x: 0.1,
            yaw: 12.3,
            pitch: -4.5,
        },
        vitals: Vitals {
            health,
            max_health: 20.0,
            absorption: 0.0,
            food: 17,
            saturation: 0.3,
            exhaustion: 1.1,
        },
        experience: Experience {
            level: 3,
            progress: 0.7,
            points: 42,
        },
        selected_slot: 4,
        inventory: vec![SlotItem {
            slot: 0,
            item: Nbt {
                root: 0,
                tags: vec![
                    NbtTag::Compound(vec![("seed".to_owned(), 1)]),
                    NbtTag::Long(i64::MIN + 1),
                ],
            },
        }],
        ender_chest: Vec::new(),
        effects: Vec::new(),
    })
}

fn open() -> (TempDir, Store) {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path()).unwrap();
    (directory, store)
}

fn claim(store: &mut Store, level: &str) -> Response {
    store.handle(Request::Claim {
        figure: FIGURE.to_owned(),
        level: level.to_owned(),
    })
}

fn release(store: &mut Store, from: &str, to: &str, health: f32) -> Response {
    store.handle(Request::Release {
        figure: FIGURE.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        snapshot: snapshot(health),
    })
}

fn leave(store: &mut Store, level: &str, health: f32) -> Response {
    store.handle(Request::Leave {
        figure: FIGURE.to_owned(),
        level: level.to_owned(),
        snapshot: Some(snapshot(health)),
    })
}

fn abort(store: &mut Store, from: &str) -> Response {
    store.handle(Request::Abort {
        figure: FIGURE.to_owned(),
        from: from.to_owned(),
    })
}

fn claimed(health: f32) -> Response {
    Response::Claimed {
        snapshot: Some(snapshot(health)),
    }
}

fn is_refused(response: &Response) -> bool {
    matches!(response, Response::Refused(CustodyError::OwnedBy(_)))
}

#[test]
fn new_figure_has_no_snapshot() {
    let (_directory, mut store) = open();
    assert_eq!(claim(&mut store, "a"), Response::Claimed { snapshot: None });
}

#[test]
fn target_receives_exactly_what_was_released() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    assert_eq!(release(&mut store, "a", "b", 13.0), Response::Done);
    assert_eq!(claim(&mut store, "b"), claimed(13.0));
}

#[test]
fn late_save_of_the_old_level_is_refused() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    release(&mut store, "a", "b", 13.0);
    assert!(is_refused(&leave(&mut store, "a", 1.0)));
    assert_eq!(claim(&mut store, "b"), claimed(13.0));
    assert!(is_refused(&leave(&mut store, "a", 1.0)));
}

#[test]
fn second_level_cannot_claim_an_online_figure() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    assert_eq!(
        claim(&mut store, "b"),
        Response::Refused(CustodyError::OwnedBy(Owner::Online {
            level: "a".to_owned()
        }))
    );
}

#[test]
fn abort_and_claim_cannot_both_win() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    release(&mut store, "a", "b", 13.0);
    assert_eq!(abort(&mut store, "a"), Response::Done);
    assert!(is_refused(&claim(&mut store, "b")));

    release(&mut store, "a", "b", 13.0);
    claim(&mut store, "b");
    assert!(is_refused(&abort(&mut store, "a")));
}

#[test]
fn figure_survives_a_disconnect_during_transit() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    release(&mut store, "a", "b", 13.0);
    assert_eq!(claim(&mut store, "a"), claimed(13.0));
}

#[test]
fn state_survives_a_service_restart() {
    let (directory, mut store) = open();
    claim(&mut store, "a");
    release(&mut store, "a", "b", 13.0);
    drop(store);
    let mut store = Store::open(directory.path()).unwrap();
    assert_eq!(claim(&mut store, "b"), claimed(13.0));
}

#[test]
fn restarted_level_frees_its_figures() {
    let (_directory, mut store) = open();
    claim(&mut store, "a");
    leave(&mut store, "a", 9.0);
    claim(&mut store, "b");
    store.handle(Request::LevelStarted {
        level: "b".to_owned(),
    });
    assert_eq!(claim(&mut store, "a"), claimed(9.0));
}

#[test]
fn figure_id_cannot_leave_the_directory() {
    let (_directory, mut store) = open();
    let response = store.handle(Request::Claim {
        figure: "../escape".to_owned(),
        level: "a".to_owned(),
    });
    assert!(matches!(response, Response::Failed(_)));
}
