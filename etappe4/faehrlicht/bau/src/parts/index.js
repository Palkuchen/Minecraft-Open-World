/** Every part of the town in the order in which it is built. */
export const PARTS = {
    musterhaus: () => import("./musterhaus.js"),
    leuchtturm: () => import("./leuchtturm.js"),
    laternenplatz: () => import("./laternenplatz.js"),
    hafen: () => import("./hafen.js"),
    "markt-werft": () => import("./markt-werft.js"),
    "gasthaus-garkueche": () => import("./gasthaus-garkueche.js"),
    "schmiede-ausruester": () => import("./schmiede-ausruester.js"),
    "lotsenhaus-lagerhaus": () => import("./lotsenhaus-lagerhaus.js"),
    wohnhaeuser: () => import("./wohnhaeuser.js"),
    "hoefe-gaerten": () => import("./hoefe-gaerten.js"),
    verstecke: () => import("./verstecke.js"),
    leben: () => import("./leben.js"),
};
