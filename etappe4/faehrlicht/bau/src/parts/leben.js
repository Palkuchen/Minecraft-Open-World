import { coverGround } from "./leben/ground/cover.js";
import { scatterRocks } from "./leben/ground/rocks.js";
import { strewShore } from "./leben/ground/shore.js";
import { buildNeck } from "./leben/neck.js";
import { buildPlaces } from "./leben/places/index.js";
import { Site } from "./leben/site.js";
import { buildStreetEnds } from "./leben/street/ends.js";
import { hangGarlands } from "./leben/street/garlands.js";
import { loadQuay, putStreetGoods } from "./leben/street/goods.js";
import { StreetLamps } from "./leben/street/lamps.js";
import { LightMap } from "./leben/street/light-map.js";
import { layTrails } from "./leben/trails.js";
import { Woods } from "./leben/trees/woods.js";

/** Returns the places a player must be able to walk to. */
export function build(canvas) {
    const site = new Site(canvas);
    const lights = new LightMap(canvas.world);
    const visits = buildStreetEnds(site, lights);
    const woods = new Woods(site);
    visits.push(...buildPlaces(site, { plant: (kind, x, z, size) => woods.plant(kind, x, z, size, { force: true }) }));
    hangGarlands(site, lights);
    new StreetLamps(site, lights).build();
    putStreetGoods(site);
    loadQuay(site);
    visits.push(...buildNeck(site, lights));
    visits.push(...layTrails(site, lights));
    woods.plantAll();
    scatterRocks(site);
    strewShore(site);
    coverGround(site, woods.shade);
    return visits;
}
