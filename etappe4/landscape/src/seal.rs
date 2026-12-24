use crate::volume::{AIR, HEIGHT, Volume, columns};

const BESIDE_AND_BELOW: [(i32, i32, i32); 5] =
    [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, -1, 0)];
const PLUG: &str = "mossy_cobblestone";

/// Closes every hole through which still water would run out, and returns how many there were.
/// Falling water is left alone, it already is where it would end up.
pub fn close_leaks(volume: &mut Volume) -> usize {
    let still = volume.id(crate::blocks::WATER);
    let mut leaks = Vec::new();
    columns(|x, z| {
        for y in 1..HEIGHT {
            if volume.get_id(x, y, z) != still {
                continue;
            }
            for (dx, dy, dz) in BESIDE_AND_BELOW {
                let (x, y, z) = (x + dx, y + dy, z + dz);
                if crate::volume::contains(x, z) && volume.get_id(x, y, z) == AIR {
                    leaks.push((x, y, z));
                }
            }
        }
    });
    leaks.sort_unstable();
    leaks.dedup();
    for (x, y, z) in &leaks {
        volume.set(*x, *y, *z, PLUG);
    }
    leaks.len()
}
