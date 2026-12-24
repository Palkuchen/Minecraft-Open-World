#!/usr/bin/env python3
"""Keeps the monsters on both levels alive and measures ticks, CPU and memory. Runs on the server host.

usage: measure.py RUNTIME_DIR OUTPUT_CSV SECONDS ARENA_JSON [MONSTERS_PER_LEVEL]
"""

import csv
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

LEVELS = ("level-a", "level-b")
SERVICES = ("proxy", "handover")
SAMPLE_SECONDS = 5
REFILL_SECONDS = 1
PROTECT_SECONDS = 2
REARM_SECONDS = 60
ANSWER_TIMEOUT = 10
POLL_SECONDS = 0.02
KIB_PER_MIB = 1024
CLOCK_TICKS = os.sysconf("SC_CLK_TCK")
STEAL_FIELD = 8

MEAN_TICK = re.compile(r"MSPT: ([\d.]+)ms")
PERCENTILES = re.compile(r"P50: ([\d.]+)ms\s*P95: ([\d.]+)ms\s*P99: ([\d.]+)ms")
ALIVE = re.compile(r"Test passed\. Count: (\d+)|(Test failed)")
PLAYERS = re.compile(r"There are (\d+)")

SETUP_COMMANDS = (
    "gamerule spawn_mobs false",
    "gamerule keep_inventory true",
)
# Azalea bots fall through the floor after a respawn, so nobody may die.
PROTECT_COMMANDS = (
    "effect give @a minecraft:resistance infinite 4 true",
    "effect give @a minecraft:regeneration infinite 4 true",
    "effect give @a minecraft:saturation infinite 0 true",
)
# A husk that drowns turns into a zombie, which would no longer be counted.
CLEANUP_COMMANDS = (
    "kill @e[type=minecraft:zombie]",
    "kill @e[type=minecraft:drowned]",
)
REARM_COMMANDS = (
    "item replace entity @a hotbar.0 with minecraft:iron_sword",
)


class Process:
    def __init__(self, runtime, name):
        self.name = name
        self.pid = int((runtime / f"{name}.pid").read_text())

    def resident_mib(self):
        status = Path(f"/proc/{self.pid}/status").read_text()
        return int(re.search(r"VmRSS:\s+(\d+)", status).group(1)) / KIB_PER_MIB

    def cpu_seconds(self):
        fields = Path(f"/proc/{self.pid}/stat").read_text().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / CLOCK_TICKS


class Level(Process):
    def __init__(self, runtime, name, spawns):
        super().__init__(runtime, name)
        self.spawns = spawns
        self.log = open(runtime / "logs" / f"{name}.log", encoding="utf-8", errors="replace")
        self.log.seek(0, os.SEEK_END)
        self.console = open(runtime / f"{name}.console", "w", encoding="utf-8")
        self.kills = 0

    def command(self, text):
        self.console.write(text + "\n")
        self.console.flush()

    def query(self, text, pattern):
        self.log.read()
        self.command(text)
        deadline = time.monotonic() + ANSWER_TIMEOUT
        answer = ""
        while time.monotonic() < deadline:
            answer += self.log.read()
            if match := pattern.search(answer):
                return match
            time.sleep(POLL_SECONDS)
        raise TimeoutError(f"{self.name}: no answer to {text!r}: {answer[-500:]!r}")

    def monsters(self):
        match = self.query("execute if entity @e[type=minecraft:husk]", ALIVE)
        return int(match.group(1) or 0)

    def refill(self, target):
        alive = self.monsters()
        # Without players the chunks are not loaded, so monsters are neither counted nor needed.
        if alive == 0 and self.players() == 0:
            return target
        for index in range(alive, target):
            x, y, z = self.spawns[index % len(self.spawns)]
            self.command(f"summon minecraft:husk {x} {y} {z}")
        return alive

    def tick_sample(self):
        mean = float(self.query("tps", MEAN_TICK).group(1))
        percentiles = [float(value) for value in self.query("tick query", PERCENTILES).groups()]
        return [mean, *percentiles]

    def players(self):
        return int(self.query("list", PLAYERS).group(1))


def ssh_cpu_seconds():
    """The SSH tunnel belongs to the test setup, so its share is reported on its own."""
    listing = subprocess.run(["ps", "-C", "sshd", "-o", "cputimes="], capture_output=True, text=True)
    return sum(int(value) for value in listing.stdout.split())


def steal_seconds():
    return int(Path("/proc/stat").read_text().split("\n", 1)[0].split()[STEAL_FIELD]) / CLOCK_TICKS


def available_mib():
    return int(re.search(r"MemAvailable:\s+(\d+)", Path("/proc/meminfo").read_text()).group(1)) / KIB_PER_MIB


def header():
    columns = ["seconds"]
    for name in LEVELS:
        columns += [f"{name}_{field}" for field in ("mean", "p50", "p95", "p99", "monsters", "kills", "players")]
    for name in LEVELS + SERVICES:
        columns += [f"{name}_mib", f"{name}_cpu"]
    return columns + ["ssh_cpu", "steal", "available_mib"]


def sample(started, levels, processes, alive):
    row = [round(time.monotonic() - started, 1)]
    for level in levels:
        row += [*level.tick_sample(), alive[level.name], level.kills, level.players()]
    for process in processes:
        row += [round(process.resident_mib(), 1), round(process.cpu_seconds(), 2)]
    return row + [ssh_cpu_seconds(), steal_seconds(), round(available_mib())]


def run_everywhere(levels, commands):
    for level in levels:
        for command in commands:
            level.command(command)


def main():
    runtime, output = Path(sys.argv[1]), Path(sys.argv[2])
    seconds = float(sys.argv[3])
    spawns = json.loads(Path(sys.argv[4]).read_text())["monsters"]
    target = int(sys.argv[5]) if len(sys.argv) > 5 else 100
    levels = [Level(runtime, name, spawns) for name in LEVELS]
    processes = levels + [Process(runtime, name) for name in SERVICES]
    run_everywhere(levels, SETUP_COMMANDS)
    started = time.monotonic()
    next_sample = next_protect = next_rearm = started
    with open(output, "w", newline="", encoding="utf-8") as file:
        writer = csv.writer(file)
        writer.writerow(header())
        while (now := time.monotonic()) - started < seconds:
            alive = {}
            for level in levels:
                alive[level.name] = level.refill(target)
                level.kills += max(0, target - alive[level.name])
            if now >= next_protect:
                next_protect += PROTECT_SECONDS
                run_everywhere(levels, PROTECT_COMMANDS)
            if now >= next_rearm:
                next_rearm += REARM_SECONDS
                run_everywhere(levels, REARM_COMMANDS + CLEANUP_COMMANDS)
            if now >= next_sample:
                next_sample += SAMPLE_SECONDS
                writer.writerow(sample(started, levels, processes, alive))
                file.flush()
            time.sleep(max(0, REFILL_SECONDS - (time.monotonic() - now)))


main()
