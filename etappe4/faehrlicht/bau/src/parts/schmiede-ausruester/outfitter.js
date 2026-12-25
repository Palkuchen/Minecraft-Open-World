import { buildHouseShell } from "../../kit/house.js";
import { buildOutfitterFront } from "./outfitter-front.js";
import { buildOutfitterYard } from "./outfitter-yard.js";
import { furnishSewingRoom } from "./sewing-room.js";
import { furnishShop } from "./shop.js";

export function buildOutfitter(canvas, house) {
    const { frame } = buildHouseShell(canvas, house);
    buildOutfitterFront(frame);
    furnishShop(frame);
    furnishSewingRoom(frame);
    buildOutfitterYard(frame);
    const places = { shop: [0, 1, -3], "place behind the counter": [0, 1, -6], "map corner": [-3, 1, -9], "sewing room": [0, 5, -4], "window seat": [0, 5, -2] };
    return Object.entries(places).map(([name, place]) => ({ name: `outfitter, ${name}`, at: frame.toWorld(...place) }));
}
