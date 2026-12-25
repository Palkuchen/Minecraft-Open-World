use azalea::{
    EntityRef, Vec3,
    ecs::prelude::With,
    entity::{Position, metadata::BlockDisplay},
};
use eyre::Result;

use super::TestBot;

/** Neighbouring parts of one border are never further apart. */
const LINK_DISTANCE: f64 = 3.1;
const MIN_CORNERS: usize = 3;
const MIN_AREA: f64 = 0.5;

/** One marked area as a client sees it: the outline around the parts that lie on the floor. */
#[derive(Clone, Debug)]
pub struct Mark {
    corners: Vec<Vec3>,
}

impl Mark {
    pub fn seen_by(bot: &TestBot) -> Result<Vec<Self>> {
        let parts = parts_seen_by(bot)?;
        // Parts can disappear between the search and the look at their position.
        let positions = parts.iter().filter_map(|part| part.position().ok());
        Ok(groups(positions.collect())
            .into_iter()
            .filter_map(Self::around)
            .collect())
    }

    /** Also counts single parts, which make no area. */
    pub fn parts_seen_by(bot: &TestBot) -> Result<usize> {
        Ok(parts_seen_by(bot)?.len())
    }

    /** Positive inside: the distance to the closest side. */
    pub fn depth(&self, position: Vec3) -> f64 {
        self.sides()
            .map(|side| side.depth(position))
            .fold(f64::INFINITY, f64::min)
    }

    /** The closest point that lies `margin` outside. */
    pub fn way_out(&self, position: Vec3, margin: f64) -> Vec3 {
        let closest = self
            .sides()
            .min_by(|left, right| left.depth(position).total_cmp(&right.depth(position)));
        closest.map_or(position, |side| {
            position - side.inward * (side.depth(position) + margin)
        })
    }

    fn around(points: Vec<Vec3>) -> Option<Self> {
        let mark = Self {
            corners: convex_hull(points),
        };
        (mark.corners.len() >= MIN_CORNERS && mark.area() > MIN_AREA).then_some(mark)
    }

    fn area(&self) -> f64 {
        let next = self.corners.iter().cycle().skip(1);
        let doubled: f64 = self
            .corners
            .iter()
            .zip(next)
            .map(|(from, to)| from.x * to.z - to.x * from.z)
            .sum();
        doubled.abs() / 2.0
    }

    fn sides(&self) -> impl Iterator<Item = Side> + '_ {
        let next = self.corners.iter().cycle().skip(1);
        self.corners
            .iter()
            .zip(next)
            .map(|(from, to)| Side::between(*from, *to))
    }
}

fn parts_seen_by(bot: &TestBot) -> Result<Vec<EntityRef>> {
    Ok(bot
        .client
        .nearest_entities_by::<&Position, With<BlockDisplay>>(|_: &Position| true)?
        .into_vec())
}

struct Side {
    start: Vec3,
    inward: Vec3,
}

impl Side {
    /** The hull runs counterclockwise, so the inside lies on the left. */
    fn between(from: Vec3, to: Vec3) -> Self {
        let length = (to.x - from.x).hypot(to.z - from.z);
        Self {
            start: from,
            inward: Vec3::new((from.z - to.z) / length, 0.0, (to.x - from.x) / length),
        }
    }

    fn depth(&self, position: Vec3) -> f64 {
        (position.x - self.start.x) * self.inward.x + (position.z - self.start.z) * self.inward.z
    }
}

fn groups(mut waiting: Vec<Vec3>) -> Vec<Vec<Vec3>> {
    let mut groups = Vec::new();
    while let Some(first) = waiting.pop() {
        let mut group = vec![first];
        let mut index = 0;
        while index < group.len() {
            let center = group[index];
            let (near, far) = waiting
                .into_iter()
                .partition(|part| part.distance_to(center) <= LINK_DISTANCE);
            group.extend::<Vec<Vec3>>(near);
            waiting = far;
            index += 1;
        }
        groups.push(group);
    }
    groups
}

/** Andrew's monotone chain, counterclockwise when x points right and z points up. */
fn convex_hull(mut points: Vec<Vec3>) -> Vec<Vec3> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
    points.dedup_by(|a, b| a.distance_to(*b) < f64::EPSILON);
    let mut hull = half_hull(points.iter());
    hull.extend(half_hull(points.iter().rev()));
    hull
}

fn half_hull<'a>(points: impl Iterator<Item = &'a Vec3>) -> Vec<Vec3> {
    let mut chain: Vec<Vec3> = Vec::new();
    for point in points {
        while let [.., before, last] = chain[..]
            && cross(before, last, *point) <= 0.0
        {
            chain.pop();
        }
        chain.push(*point);
    }
    chain.pop();
    chain
}

fn cross(origin: Vec3, a: Vec3, b: Vec3) -> f64 {
    (a.x - origin.x) * (b.z - origin.z) - (a.z - origin.z) * (b.x - origin.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64) -> Vec<Vec3> {
        [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]
            .map(|(dx, z)| Vec3::new(x + dx, 0.0, z))
            .to_vec()
    }

    #[test]
    fn measures_depth_and_finds_the_way_out() {
        let mark = Mark::around(square(0.0)).unwrap();
        let inside = Vec3::new(1.5, 0.0, 1.0);
        assert!((mark.depth(inside) - 0.5).abs() < 1e-9);
        let out = mark.way_out(inside, 1.0);
        assert!((out.x - 3.0).abs() < 1e-9 && (out.z - 1.0).abs() < 1e-9);
        assert!(mark.depth(out) < 0.0);
    }

    #[test]
    fn separates_areas_and_ignores_single_spots() {
        let mut parts = square(0.0);
        parts.extend(square(10.0));
        parts.extend([Vec3::new(5.0, 0.0, 20.0); 4]);
        let marks: Vec<_> = groups(parts).into_iter().filter_map(Mark::around).collect();
        assert_eq!(marks.len(), 2);
    }
}
