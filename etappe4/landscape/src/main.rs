mod anvil;
mod blocks;
mod flora;
mod hull;
mod noise;
mod places;
mod seal;
mod terrain;
mod town;
mod viewpoints;
mod volume;

use std::{env, fs, path::Path, process::ExitCode};

use eyre::{Result, WrapErr as _, bail, ensure};
use terrain::{Terrain, river::SEA_LEVEL};
use volume::Volume;

const USAGE: &str = "usage: landscape SEED WORLD_FOLDER";
const REGIONS: &str = "dimensions/minecraft/overworld/region";
const VIEWPOINTS: &str = "viewpoints.txt";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:?}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [seed, world] = &args[..] else {
        bail!(USAGE)
    };
    let regions = Path::new(world).join(REGIONS);
    ensure!(!regions.exists(), "{} already exists", regions.display());

    let terrain = Terrain::new(seed.parse().wrap_err(USAGE)?);
    let volume = build(&terrain);
    fs::create_dir_all(world)?;
    viewpoints::write(&terrain, &volume, &Path::new(world).join(VIEWPOINTS))?;
    anvil::write(&volume, |x, z| biome(&terrain, x, z), &regions)
}

fn build(terrain: &Terrain) -> Volume {
    let mut volume = Volume::new();
    terrain::surface::build(terrain, &mut volume);
    places::build(terrain, &mut volume);
    town::build(&mut volume, terrain.noise);
    flora::grow(terrain, &mut volume, &places::clearings());
    let leaks = seal::close_leaks(&mut volume);
    blocks::connect_fences(&mut volume);
    println!(
        "{leaks} leaks closed, {} block states",
        volume.state_count()
    );
    volume
}

/// Only colours and fog depend on the biome, see `datapack`.
fn biome(terrain: &Terrain, x: i32, z: i32) -> &'static str {
    let column = terrain.at(x, z);
    match () {
        () if column.ground < SEA_LEVEL - 6 => "ocean",
        () if column.reach.shore < 40.0 && column.reach.level < 80 => "meadow",
        () if z < -110 || column.ground > 100 => "taiga",
        () => "plains",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use volume::{HEIGHT, columns};

    const SEED: u64 = 7;

    fn fingerprint(seed: u64) -> Vec<(i32, String)> {
        let terrain = Terrain::new(seed);
        let volume = build(&terrain);
        let mut tops = Vec::new();
        columns(|x, z| {
            let top = (0..HEIGHT)
                .rev()
                .find(|y| !volume.is_air(x, *y, z))
                .unwrap_or(0);
            tops.push((top, volume.get(x, top, z).to_owned()));
        });
        tops
    }

    #[test]
    fn a_seed_always_gives_the_same_land_and_another_seed_a_new_one() {
        let first = fingerprint(SEED);
        assert_eq!(first, fingerprint(SEED));
        assert_ne!(first, fingerprint(SEED + 1));
    }

    #[test]
    fn no_water_runs_out() {
        for seed in SEED..SEED + 3 {
            let mut volume = build(&Terrain::new(seed));
            assert_eq!(seal::close_leaks(&mut volume), 0);
        }
    }

    #[test]
    fn paths_have_no_step_higher_than_one_block() {
        for seed in SEED..SEED + 3 {
            let terrain = Terrain::new(seed);
            for trail in &terrain.trails {
                for pair in trail.profile.windows(2) {
                    assert!(
                        (pair[0].round() - pair[1].round()).abs() <= 1.0,
                        "seed {seed}"
                    );
                }
            }
        }
    }
}
