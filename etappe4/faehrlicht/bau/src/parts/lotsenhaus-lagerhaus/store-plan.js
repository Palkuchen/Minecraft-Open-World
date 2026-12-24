/** Local measures: the front wall stands at z = 0, x grows to the north, the square lies at positive x. */
export const STORE = {
    half: 9,
    back: -14,
    middle: -7,
    upper: 4,
    eaves: 9,
    /** Open from the ground to the rafters in front of the high shelves. */
    well: { half: 3, back: -12, front: -9 },
    stair: { from: 4, rows: [-2, -1] },
    /** Between the hall and the lockers. */
    partition: -4,
    backDoor: -5,
    office: { west: 4, front: -9 },
    gate: { from: -8, to: -6 },
    hoist: { y: 14, reach: 12 },
};
