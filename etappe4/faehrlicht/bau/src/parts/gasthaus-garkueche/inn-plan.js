/** Local measures: the front wall stands at z = 0, x grows to the north, y = 0 is the ground floor. */
export const INN = {
    half: 12,
    back: -14,
    middle: -7,
    upper: 4,
    eaves: 9,
    roofLimit: 21,
    /** Walls between the hall and the guest rooms. */
    partition: 7,
    /** The hall is open to the keel above the bar. */
    opening: { half: 3, back: -7 },
    stair: { bottom: 4, rows: [-13, -12] },
};
