/**
 * What makes every home its own: `base` is the material of the ground floor, `accent` the color of door and
 * shutters, `ends` the reach of a hull beyond the left and the right wall, `features` the things built on it.
 * Left and right are as seen from the street, neighbours never share their main feature.
 */
export const PLANS = {
    // Lower town: narrow and full of work
    "haus-1": { base: "stone", accent: "spruce", theme: "ropemaker", features: [["oriel", { half: 1 }], ["leanTo", { side: "left", from: -3, to: -1, goods: "ropes" }], ["crates", { side: -1 }], ["laundry", { from: 0, to: 2 }]] },
    "haus-2": { base: "tuff", accent: "warped", ends: [2, 1], features: [["balcony", { half: 2 }], ["net", { side: "left", from: -1, to: 1 }], ["smokingChimney", {}], ["crates", {}], ["boat", { side: "back" }]] },
    "haus-3": { accent: "oak", theme: "fishers", features: [["shedDormer", { half: 2 }], ["net", { side: "right", from: -1, to: 1 }], ["boat", { side: "left" }], ["crates", { side: 1 }], ["laundry", {}]] },
    "haus-4": { base: "spruce", accent: "birch", ends: [2, 2], features: [["crossGable", { half: 3 }], ["leanTo", { side: "right", from: -2, goods: "boat" }], ["slimChimney", {}], ["net", { side: "back", from: -1, to: 2 }], ["crates", { side: 1 }]] },
    "haus-5": { base: "stone", accent: "warped", ends: [1, 1], features: [["porch", { depth: 2 }], ["outerChimney", { side: "left", x: -2 }], ["leanTo", { side: "right", from: -3, to: 0, goods: "workbench" }], ["dormer", { x: 3 }], ["dormer", { x: -3 }], ["crates", { side: -1 }], ["laundry", {}]] },
    "haus-6": { base: "mud", accent: "spruce", features: [["outerStair", { side: "left" }], ["shedDormer", { half: 3 }], ["twinChimney", { x: 3 }], ["crates", { side: -1 }], ["net", { side: "right", from: -1, to: 1 }], ["leanTo", { side: "back", from: -2, to: 3, goods: "firewood" }]] },
    "haus-7": { base: "oak", accent: "birch", theme: "modelBoats", features: [["crossGable", { half: 4 }], ["porch", { depth: 2, posts: false }], ["leanTo", { side: "left", from: -3, to: 0, goods: "boat" }], ["crates", {}]] },

    // Middle town: a bit of everything
    "haus-8": { accent: "warped", ends: [2, 0], features: [["dormer", {}], ["leanTo", { side: "left", goods: "seat" }], ["twinChimney", { x: -2 }], ["beds", {}], ["laundry", { from: -2, to: 1 }]] },
    "haus-10": { base: "tuff", accent: "birch", features: [["crossGable", { half: 3 }], ["outerChimney", { side: "right", x: 2 }], ["leanTo", { side: "left", goods: "firewood" }], ["fence", {}], ["kitchenGarden", {}]] },
    "haus-11": { base: "mud", accent: "oak", features: [["porch", { depth: 2, posts: false }], ["shedDormer", { half: 2 }], ["slimChimney", {}], ["leanTo", { side: "right", goods: "barrels" }], ["climber", { x: -4 }], ["beds", {}]] },
    "haus-12": { base: "stone", accent: "warped", features: [["oriel", { half: 2 }], ["outerStair", { side: "left" }], ["flowerBoxes", { xs: [-4, 4] }], ["smokingChimney", {}], ["beds", {}], ["laundry", {}]] },
    "haus-13": { accent: "jungle", theme: "musician", features: [["veranda", {}], ["dormer", {}], ["leanTo", { side: "right", from: -1, goods: "seat" }], ["kitchenGarden", {}]] },
    "haus-14": { base: "stone", accent: "birch", ends: [2, 1], features: [["balcony", { half: 3 }], ["dormer", {}], ["boat", { side: "left" }], ["net", { side: "right", from: -1, to: 1 }], ["twinChimney", {}], ["beds", {}]] },
    "haus-15": { base: "oak", accent: "warped", ends: [2, 2], theme: "mapmaker", features: [["crossGable", { half: 3 }], ["outerChimney", { side: "left", x: 0 }], ["pergola", { side: "right" }], ["hedge", {}], ["laundry", {}]] },

    // Upper town: quiet, with gardens
    "haus-16": { accent: "birch", ends: [2, 0], features: [["crossGable", { half: 4 }], ["flowerBoxes", { xs: [-4, 4] }], ["twinChimney", { x: 4 }], ["hedge", {}], ["pergola", { side: "back" }]] },
    "haus-17": { base: "stone", accent: "pale_oak", ends: [0, 2], features: [["balcony", { half: 2 }], ["dormer", { x: 3 }], ["dormer", { x: -3 }], ["slimChimney", { x: -3 }], ["fence", {}], ["kitchenGarden", {}]] },
    "haus-18": { accent: "warped", ends: [0, 0], features: [["porch", { depth: 2 }], ["dormer", { side: "back" }], ["smokingChimney", {}], ["hedge", {}], ["laundry", {}]] },
    "haus-19": { base: "tuff", accent: "birch", features: [["crossGable", { half: 4 }], ["pergola", { side: "left" }], ["slimChimney", { x: 3 }], ["fence", {}], ["kitchenGarden", {}]] },
    "haus-20": { base: "stone", accent: "warped", theme: "captain", features: [["balcony", { half: 3 }], ["outerChimney", { side: "right", x: 0 }], ["shedDormer", { half: 3 }], ["flowerBoxes", { xs: [-4, 4] }], ["hedge", {}], ["pergola", { side: "back" }]] },
    "haus-21": { accent: "pale_oak", features: [["oriel", { half: 2 }], ["dormer", {}], ["leanTo", { side: "right", goods: "seat" }], ["slimChimney", {}], ["fence", {}], ["kitchenGarden", {}]] },
    "haus-22": { base: "stone", accent: "spruce", features: [["shedDormer", { half: 3 }], ["porch", { depth: 2, posts: false }], ["outerChimney", { side: "left", x: 2 }], ["hedge", {}], ["leanTo", { side: "back", from: -3, to: 2, goods: "firewood" }]] },
    "haus-23": { base: "tuff", accent: "birch", features: [["outerStair", { side: "right" }], ["flowerBoxes", { xs: [-2, 2] }], ["dormer", {}], ["twinChimney", { x: -2 }], ["beds", {}], ["climber", { x: 4, height: 7 }], ["laundry", {}]] },
    "haus-25": { accent: "warped", ends: [1, 1], features: [["balcony", { half: 2 }], ["dormer", { x: 0 }], ["pergola", { side: "right", from: 0, to: 3 }], ["outerChimney", { side: "left", x: 2 }], ["hedge", {}], ["kitchenGarden", {}]] },
    "haus-26": { base: "stone", accent: "oak", ends: [2, 2], features: [["oriel", { half: 1 }], ["crossGable", { half: 3 }], ["leanTo", { side: "left", goods: "seat" }], ["slimChimney", {}], ["fence", {}], ["laundry", {}]] },
    "haus-27": { accent: "birch", ends: [2, 2], features: [["veranda", { to: 1 }], ["dormer", { x: -4 }], ["dormer", {}], ["twinChimney", { x: -4 }], ["kitchenGarden", {}], ["climber", { side: "right", x: 4, height: 5 }]] },
    "haus-28": { base: "oak", accent: "pale_oak", ends: [2, 2], features: [["crossGable", { half: 4 }], ["pergola", { side: "right" }], ["smokingChimney", {}], ["hedge", {}], ["laundry", {}]] },
    "haus-29": { accent: "warped", ends: [2, 2], theme: "gardener", features: [["porch", { depth: 2 }], ["dormer", { x: 3 }], ["dormer", { x: -3 }], ["glasshouse", { side: "right" }], ["climber", { x: -5 }], ["fence", {}], ["kitchenGarden", {}]] },
    "haus-30": { base: "stone", accent: "birch", ends: [2, 2], theme: "beekeeper", features: [["porch", { depth: 3 }], ["dormer", { x: 3 }], ["dormer", { x: -3 }], ["leanTo", { side: "left", to: 2, goods: "seat" }], ["hives", { side: "right" }], ["hedge", {}], ["kitchenGarden", {}]] },
};
