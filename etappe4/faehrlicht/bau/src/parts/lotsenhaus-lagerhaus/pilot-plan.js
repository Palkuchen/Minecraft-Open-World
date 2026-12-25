/** Local measures: the front wall stands at z = 0, x grows to the north, the square lies at negative x. */
export const PILOT = {
    half: 10,
    back: -14,
    middle: -7,
    upper: 4,
    eaves: 9,
    roofLimit: 20,
    /** The hall is open to the keel above the eastern half of the map table. */
    opening: { from: 4, to: 9, back: -5 },
    stair: { from: -3, rows: [-13, -12] },
    backDoor: -5,
    /** The octagonal lookout around the corner between street and square. */
    tower: { x: -10, z: 0, deck: 9, eaves: 14 },
    /** A row of stern windows above the square. */
    stern: { from: -11, to: -3 },
};
export const COPPER = "waxed_oxidized_cut_copper";
