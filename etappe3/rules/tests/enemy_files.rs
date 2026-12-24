use std::{fs, path::Path};

use combat_rules::enemy::Description;

const PLAYER_HEALTH: f32 = 20.0;

#[test]
fn every_enemy_file_is_valid_and_fair() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../enemies");
    let mut files = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let enemy = Description::parse(&text).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        let attacks = enemy.phases.iter().flat_map(|phase| &phase.attacks);
        for attack in attacks {
            assert!(attack.damage < PLAYER_HEALTH, "{path:?}: {}", attack.name);
        }
        files += 1;
    }
    assert!(files > 0);
}
