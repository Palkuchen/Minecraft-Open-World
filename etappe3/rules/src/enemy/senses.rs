use crate::geometry::Point;

#[derive(Clone, Copy, Debug)]
pub struct Target<Id> {
    pub id: Id,
    pub position: Point,
}

/// What an enemy knows about its surroundings in one tick.
#[derive(Clone, Copy, Debug)]
pub struct Senses<'a, Id> {
    pub position: Point,
    /// Share of the full health, from 0 to 1.
    pub health: f64,
    pub targets: &'a [Target<Id>],
}

impl<Id: Clone> Senses<'_, Id> {
    /// Everybody the enemy may follow, nearest first, with the distance to the enemy.
    pub(super) fn reachable(&self, home: Point, sight: f64, leash: f64) -> Vec<(Target<Id>, f64)> {
        let mut found: Vec<_> = self
            .targets
            .iter()
            .filter(|target| home.horizontal_distance(target.position) <= leash)
            .map(|target| {
                let distance = self.position.horizontal_distance(target.position);
                (target.clone(), distance)
            })
            .filter(|(_, distance)| *distance <= sight)
            .collect();
        found.sort_by(|(_, left), (_, right)| left.total_cmp(right));
        found
    }
}
