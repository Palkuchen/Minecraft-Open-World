import * as THREE from "three";
import { MATERIALS } from "./materials.js";
import { eachQuad, eachThinBlock } from "./mesh.js";
import { AREAS, HOUSES, LAND_GATE, LEVELS, LIGHTHOUSE, RESIDENT_SPOTS, SECRETS, SEA_LEVEL, SHIPYARD, VIEWS, WEST_GATE } from "./plan.js";
import { buildTown } from "./town.js";

const HORIZON = "#f3a76a";
const ZENITH = "#8f94c4";
const FIELD_OF_VIEW = 68;
const FOG = { near: 170, far: 620 };
const WALK_SPEED = 14;
const FAST = 4;
const LOOK_SPEED = 0.0032;
const TOUCH_WALK = 0.09;
const FACE_LIGHT = { "0,1": 0.86, "0,-1": 0.92, "1,1": 1, "1,-1": 0.55, "2,1": 0.8, "2,-1": 0.76 };
const KEYS = { KeyW: [0, 0, 1], ArrowUp: [0, 0, 1], KeyS: [0, 0, -1], ArrowDown: [0, 0, -1], KeyA: [-1, 0, 0], ArrowLeft: [-1, 0, 0], KeyD: [1, 0, 0], ArrowRight: [1, 0, 0], Space: [0, 1, 0], ShiftLeft: [0, -1, 0] };
const UPRIGHT = new Set(["post", "rope"]);
const LABEL_RANGE = 230;
const LABEL_HEIGHT = 16;

const find = (id) => document.getElementById(id);

class Look {
    constructor(camera) {
        this.camera = camera;
        this.yaw = 0;
        this.pitch = 0;
        this.keys = new Set();
    }

    goTo({ eye, target }) {
        this.camera.position.set(...eye);
        const [dx, dy, dz] = target.map((value, axis) => value - eye[axis]);
        this.yaw = Math.atan2(-dx, -dz);
        this.pitch = Math.atan2(dy, Math.hypot(dx, dz));
        this.apply();
    }

    turn(dx, dy) {
        this.yaw += dx * LOOK_SPEED;
        this.pitch = Math.max(-1.5, Math.min(1.5, this.pitch + dy * LOOK_SPEED));
        this.apply();
    }

    apply() {
        this.camera.rotation.set(this.pitch, this.yaw, 0, "YXZ");
    }

    move(right, up, forward) {
        const step = new THREE.Vector3(right, 0, -forward).applyEuler(this.camera.rotation);
        step.y += up;
        this.camera.position.add(step);
        this.camera.position.y = Math.max(SEA_LEVEL + 1.5, this.camera.position.y);
    }

    walk(seconds) {
        const distance = seconds * WALK_SPEED * (this.keys.has("ControlLeft") ? FAST : 1);
        let moved = false;
        for (const key of this.keys) {
            if (KEYS[key]) {
                this.move(...KEYS[key].map((part) => part * distance));
                moved = true;
            }
        }
        return moved;
    }
}

function buildGeometry(grid, wanted) {
    const positions = [];
    const colors = [];
    const indices = [];
    const palette = MATERIALS.map(({ color }) => new THREE.Color(color));
    const { west, bottom, north } = grid.bounds;
    eachQuad(grid, ({ origin, u, v, width, height, axis, sign, material }) => {
        if (!wanted(MATERIALS[material])) {
            return;
        }
        const start = positions.length / 3;
        const light = FACE_LIGHT[`${axis},${sign}`];
        for (const [a, b] of [[0, 0], [width, 0], [width, height], [0, height]]) {
            const corner = [...origin];
            corner[u] += a;
            corner[v] += b;
            positions.push(corner[0] + west, corner[1] + bottom, corner[2] + north);
            const { r, g, b: blue } = palette[material];
            colors.push(r * light, g * light, blue * light);
        }
        const flipped = (axis === 2) === sign > 0;
        indices.push(...(flipped ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]).map((index) => start + index));
    });
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    geometry.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
    geometry.setIndex(indices);
    geometry.computeVertexNormals();
    return geometry;
}

function buildThinBlocks(grid) {
    const blocks = MATERIALS.map(() => []);
    eachThinBlock(grid, (block) => blocks[block.material].push(block));
    return blocks.flatMap((places, material) => {
        if (places.length === 0) {
            return [];
        }
        const { color, glows, size } = MATERIALS[material];
        const Material = glows ? THREE.MeshBasicMaterial : THREE.MeshLambertMaterial;
        const height = UPRIGHT.has(MATERIALS[material].name) ? 1 : size;
        const mesh = new THREE.InstancedMesh(new THREE.BoxGeometry(size, height, size), new Material({ color }), places.length);
        places.forEach(({ x, y, z }, index) => mesh.setMatrixAt(index, new THREE.Matrix4().makeTranslation(x + 0.5, y + height / 2, z + 0.5)));
        return [mesh];
    });
}

function buildSky() {
    const canvas = document.createElement("canvas");
    canvas.width = 4;
    canvas.height = 256;
    const context = canvas.getContext("2d");
    const gradient = context.createLinearGradient(0, 0, 0, canvas.height);
    [[0, ZENITH], [0.36, "#a9a0c0"], [0.45, "#e6a98a"], [0.5, HORIZON], [1, "#6f7f86"]].forEach(([stop, color]) => gradient.addColorStop(stop, color));
    context.fillStyle = gradient;
    context.fillRect(0, 0, canvas.width, canvas.height);
    const texture = new THREE.CanvasTexture(canvas);
    texture.colorSpace = THREE.SRGBColorSpace;
    return new THREE.Mesh(new THREE.SphereGeometry(1500, 32, 32), new THREE.MeshBasicMaterial({ map: texture, side: THREE.BackSide, fog: false }));
}

function buildScene(grid) {
    const scene = new THREE.Scene();
    scene.fog = new THREE.Fog("#d9a78c", FOG.near, FOG.far);
    scene.add(buildSky());
    const sun = new THREE.Mesh(new THREE.PlaneGeometry(90, 90), new THREE.MeshBasicMaterial({ color: "#fff3c4", fog: false }));
    sun.position.set(-1300, 190, 0);
    sun.rotation.y = Math.PI / 2;
    scene.add(sun);
    scene.add(new THREE.HemisphereLight("#d9d4ee", "#a58a72", 2.1));
    const evening = new THREE.DirectionalLight("#ffc58a", 1.5);
    evening.position.set(-250, 190, 90);
    evening.castShadow = true;
    evening.shadow.mapSize.set(4096, 4096);
    Object.assign(evening.shadow.camera, { left: -270, right: 270, top: 270, bottom: -270, near: 1, far: 800 });
    evening.shadow.bias = -0.0006;
    evening.shadow.normalBias = 0.5;
    evening.target.position.set(-125, 70, 0);
    scene.add(evening, evening.target);
    const solid = new THREE.Mesh(buildGeometry(grid, ({ glows }) => !glows), new THREE.MeshLambertMaterial({ vertexColors: true }));
    solid.castShadow = true;
    solid.receiveShadow = true;
    const glowing = new THREE.Mesh(buildGeometry(grid, ({ glows }) => glows), new THREE.MeshBasicMaterial({ vertexColors: true }));
    const sea = new THREE.Mesh(new THREE.PlaneGeometry(3000, 3000), new THREE.MeshLambertMaterial({ color: "#2f6f7a" }));
    sea.rotation.x = -Math.PI / 2;
    sea.position.y = SEA_LEVEL + 0.9;
    scene.add(solid, glowing, sea, ...buildThinBlocks(grid));
    return scene;
}

function markers() {
    const onLevel = ({ x, z, level }, lift) => new THREE.Vector3(x, LEVELS[level].ground + lift, z);
    const places = [
        ...HOUSES.filter((house) => house.id !== "bootsschuppen").map((house) => ({ text: house.name, point: onLevel(house, LABEL_HEIGHT), kind: "ort" })),
        ...[...AREAS, WEST_GATE, { ...SHIPYARD, level: 0 }].map((place) => ({ text: place.name, point: onLevel(place, 14), kind: "ort" })),
        { text: "Leuchtturm", point: new THREE.Vector3(LIGHTHOUSE.x, 148, LIGHTHOUSE.z), kind: "ort" },
        { text: "Landtor", point: new THREE.Vector3(LAND_GATE.x, 95, LAND_GATE.z), kind: "ort" },
    ];
    const residents = RESIDENT_SPOTS.map((spot) => ({ text: spot.name, point: onLevel(spot, 4), kind: spot.kind }));
    const secrets = SECRETS.map((secret) => ({ text: secret.name, point: onLevel(secret, 4), kind: "geheim" }));
    return [...places, ...residents, ...secrets];
}

class Labels {
    constructor(container) {
        this.shown = new Set(["ort"]);
        this.entries = markers().map((marker) => {
            const element = document.createElement("span");
            element.className = `label ${marker.kind}`;
            element.textContent = marker.text;
            container.append(element);
            return { ...marker, element };
        });
    }

    toggle(kinds) {
        const turnOn = !this.shown.has(kinds[0]);
        kinds.forEach((kind) => (turnOn ? this.shown.add(kind) : this.shown.delete(kind)));
        return turnOn;
    }

    place(camera, width, height) {
        const taken = [];
        const visible = this.entries
            .map((entry) => ({ entry, distance: entry.point.distanceTo(camera.position), spot: entry.point.clone().project(camera) }))
            .sort((a, b) => a.distance - b.distance);
        for (const { entry, distance, spot } of visible) {
            const x = ((spot.x + 1) / 2) * width;
            const y = ((1 - spot.y) / 2) * height;
            const half = entry.text.length * 4 + 10;
            const free = !taken.some((other) => Math.abs(other.x - x) < other.half + half && Math.abs(other.y - y) < 24);
            const show = this.shown.has(entry.kind) && spot.z < 1 && distance < LABEL_RANGE && Math.abs(spot.x) < 1 && Math.abs(spot.y) < 1 && free;
            entry.element.hidden = !show;
            if (show) {
                taken.push({ x, y, half });
                entry.element.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
            }
        }
    }
}

class Viewer {
    constructor(canvas) {
        this.canvas = canvas;
        this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
        this.renderer.shadowMap.enabled = true;
        this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;
        this.renderer.shadowMap.autoUpdate = false;
        this.renderer.shadowMap.needsUpdate = true;
        this.renderer.setPixelRatio(Math.min(2, window.devicePixelRatio));
        this.camera = new THREE.PerspectiveCamera(FIELD_OF_VIEW, 1, 0.2, 3500);
        this.look = new Look(this.camera);
        this.labels = new Labels(find("labels"));
        this.scene = buildScene(buildTown().grid);
        this.changed = true;
        this.resize();
        this.listen();
    }

    resize() {
        const { clientWidth, clientHeight } = this.canvas.parentElement;
        this.renderer.setSize(clientWidth, clientHeight, false);
        this.camera.aspect = clientWidth / clientHeight;
        this.camera.fov = clientWidth < clientHeight ? FIELD_OF_VIEW + 14 : FIELD_OF_VIEW;
        this.camera.updateProjectionMatrix();
        this.changed = true;
    }

    show(view) {
        this.look.goTo(view);
        this.changed = true;
    }

    draw() {
        const { clientWidth, clientHeight } = this.canvas.parentElement;
        this.camera.updateMatrixWorld();
        this.renderer.render(this.scene, this.camera);
        this.labels.place(this.camera, clientWidth, clientHeight);
        this.changed = false;
    }

    listen() {
        const pointers = new Map();
        this.canvas.addEventListener("pointerdown", (event) => {
            this.canvas.setPointerCapture(event.pointerId);
            pointers.set(event.pointerId, event);
        });
        this.canvas.addEventListener("pointermove", (event) => {
            const last = pointers.get(event.pointerId);
            if (!last) {
                return;
            }
            const [dx, dy] = [event.clientX - last.clientX, event.clientY - last.clientY];
            if (pointers.size > 1) {
                this.look.move(-dx * TOUCH_WALK, 0, dy * TOUCH_WALK);
            } else {
                this.look.turn(dx, dy);
            }
            pointers.set(event.pointerId, event);
            this.changed = true;
        });
        for (const end of ["pointerup", "pointercancel"]) {
            this.canvas.addEventListener(end, (event) => pointers.delete(event.pointerId));
        }
        this.canvas.addEventListener("wheel", (event) => {
            event.preventDefault();
            this.look.move(0, 0, -event.deltaY * 0.05);
            this.changed = true;
        }, { passive: false });
        window.addEventListener("keydown", (event) => {
            if (KEYS[event.code] || event.code === "ControlLeft") {
                event.preventDefault();
                this.look.keys.add(event.code);
            }
        });
        window.addEventListener("keyup", (event) => this.look.keys.delete(event.code));
        window.addEventListener("blur", () => this.look.keys.clear());
        window.addEventListener("resize", () => this.resize());
    }

    run() {
        let last = performance.now();
        const frame = (now) => {
            const seconds = Math.min(0.1, (now - last) / 1000);
            last = now;
            if (this.look.walk(seconds) || this.changed) {
                this.draw();
            }
            requestAnimationFrame(frame);
        };
        requestAnimationFrame(frame);
    }
}

function addButtons(viewer) {
    for (const view of VIEWS) {
        const button = document.createElement("button");
        button.textContent = view.name;
        button.addEventListener("click", () => viewer.show(view));
        find("views").append(button);
    }
    for (const [id, kinds] of [["places", ["ort"]], ["residents", ["arbeit", "treff"]], ["secrets", ["geheim"]]]) {
        find(id).addEventListener("click", (event) => {
            event.currentTarget.setAttribute("aria-pressed", viewer.labels.toggle(kinds));
            viewer.changed = true;
        });
    }
    find("closer").addEventListener("click", () => {
        viewer.look.move(0, 0, 12);
        viewer.changed = true;
    });
    find("away").addEventListener("click", () => {
        viewer.look.move(0, 0, -12);
        viewer.changed = true;
    });
}

try {
    const viewer = new Viewer(find("scene"));
    addButtons(viewer);
    viewer.show(VIEWS[0]);
    viewer.draw();
    viewer.run();
    find("loading").remove();
    window.faehrlicht = viewer;
} catch (error) {
    find("loading").textContent = `Die 3D-Ansicht konnte nicht starten: ${error.message}`;
}
