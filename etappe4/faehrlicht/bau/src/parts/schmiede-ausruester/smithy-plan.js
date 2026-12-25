import { STYLES } from "../../kit/styles.js";

/** Local measures of the smithy: x runs north along the street, the hall lies behind the arch, the rooms south of it. */
export const HALF = 8;
export const BACK = -12;
export const EAVES = 5;
export const PARTITION = -2;
export const ROOM_WALL = -7;
export const ARCH = { x: 3, halfWidth: 3 };
export const SHAFT = { west: 2, east: 4, back: -13, front: -11 };
export const YARD_DOOR = 7;
export const STYLE = { ...STYLES[3], tiles: "deepslate_tile" };
export const POST = `${STYLE.frame}[axis=y]`;
export const BEAM = `${STYLE.frame}[axis=x]`;
export const CROSS_BEAM = `${STYLE.frame}[axis=z]`;
export const STONE = "tuff_bricks";
