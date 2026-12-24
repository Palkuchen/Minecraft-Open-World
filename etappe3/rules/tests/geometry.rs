use combat_rules::geometry::{Area, Direction, Point, Shape};

const ORIGIN: Point = Point::new(10.0, 64.0, -5.0);
const NUDGE: f64 = 0.01;

fn area(shape: Shape) -> Area {
    Area {
        shape,
        origin: ORIGIN,
        facing: Direction::from_yaw(-90.0),
    }
}

fn shapes() -> [Area; 3] {
    [
        area(Shape::Circle { radius: 3.0 }),
        area(Shape::Cone {
            length: 4.0,
            degrees: 90.0,
        }),
        area(Shape::Lane {
            length: 6.0,
            width: 2.0,
        }),
    ]
}

fn at(x: f64, z: f64) -> Point {
    Point::new(ORIGIN.x + x, ORIGIN.y, ORIGIN.z + z)
}

#[test]
fn yaw_matches_minecraft() {
    let east = Direction::from_yaw(-90.0);
    assert!((east.x - 1.0).abs() < 1e-9 && east.z.abs() < 1e-9);
}

#[test]
fn shapes_cover_what_lies_ahead() {
    let [circle, cone, lane] = shapes();
    assert!(circle.contains(at(-2.9, 0.0)) && !circle.contains(at(-3.1, 0.0)));
    assert!(cone.contains(at(2.5, 2.4)) && !cone.contains(at(2.0, 2.1)));
    assert!(!cone.contains(at(-1.0, 0.0)) && !cone.contains(at(3.5, 2.5)));
    assert!(lane.contains(at(5.9, -0.9)) && !lane.contains(at(5.9, 1.1)));
    assert!(!lane.contains(at(-0.1, 0.0)) && !lane.contains(at(6.1, 0.0)));
}

#[test]
fn nobody_is_hit_on_another_floor() {
    for area in shapes() {
        let inside = at(1.0, 0.0);
        assert!(area.contains(inside));
        assert!(!area.contains(Point::new(inside.x, inside.y + 2.5, inside.z)));
    }
}

/// What players see must be what hits them: every drawn point lies on the border.
#[test]
fn the_outline_is_the_border() {
    let center_of = |area: &Area| match area.shape {
        Shape::Circle { .. } => ORIGIN,
        Shape::Cone { length, .. } | Shape::Lane { length, .. } => {
            ORIGIN.moved(area.facing, length / 2.0)
        }
    };
    for area in shapes() {
        let center = center_of(&area);
        for point in area.outline() {
            let outward = Direction::between(center, point).unwrap();
            assert!(area.contains(point.moved(outward, -NUDGE)), "{point:?}");
            assert!(!area.contains(point.moved(outward, NUDGE)), "{point:?}");
        }
    }
}
