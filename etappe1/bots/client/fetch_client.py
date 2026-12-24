"""Downloads the unmodified Minecraft client from Mojang and writes its class path."""

import concurrent.futures
import hashlib
import json
import pathlib
import sys
import urllib.request

MANIFEST_URL = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
ASSET_URL = "https://resources.download.minecraft.net"
PARALLEL_DOWNLOADS = 16
ATTEMPTS = 3


def sha1_matches(path, sha1):
    return path.exists() and hashlib.sha1(path.read_bytes()).hexdigest() == sha1


def download(url, path, sha1):
    if sha1_matches(path, sha1):
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    for attempt in range(ATTEMPTS):
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                path.write_bytes(response.read())
        except OSError:
            if attempt == ATTEMPTS - 1:
                raise
            continue
        if sha1_matches(path, sha1):
            return
    raise RuntimeError(f"wrong checksum for {url}")


def read_json(url):
    with urllib.request.urlopen(url, timeout=60) as response:
        return json.load(response)


def runs_on_linux(library):
    rules = library.get("rules")
    if not rules:
        return True
    allowed = False
    for rule in rules:
        if rule.get("os", {}).get("name", "linux") == "linux":
            allowed = rule["action"] == "allow"
    return allowed


def main(version_id, target):
    target = pathlib.Path(target).resolve()
    versions = read_json(MANIFEST_URL)["versions"]
    version = read_json(next(v["url"] for v in versions if v["id"] == version_id))

    client = version["downloads"]["client"]
    jobs = [(client["url"], target / "client.jar", client["sha1"])]
    for library in filter(runs_on_linux, version["libraries"]):
        artifact = library["downloads"]["artifact"]
        jobs.append((artifact["url"], target / "libraries" / artifact["path"], artifact["sha1"]))
    class_path = ":".join(str(path) for _, path, _ in jobs)

    index = version["assetIndex"]
    index_path = target / "assets" / "indexes" / f"{index['id']}.json"
    download(index["url"], index_path, index["sha1"])
    for asset in json.loads(index_path.read_text())["objects"].values():
        name = asset["hash"]
        relative = f"{name[:2]}/{name}"
        jobs.append((f"{ASSET_URL}/{relative}", target / "assets" / "objects" / relative, name))

    with concurrent.futures.ThreadPoolExecutor(PARALLEL_DOWNLOADS) as pool:
        list(pool.map(lambda job: download(*job), jobs))
    (target / "classpath.txt").write_text(class_path)
    (target / "asset_index.txt").write_text(index["id"])
    print(f"{len(jobs)} files ready in {target}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
