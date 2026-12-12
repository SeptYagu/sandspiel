"""Private, single-owner save store. Storage only; never exposes a network port."""
import base64
import binascii
from contextlib import contextmanager
import json
import re
import sqlite3
import time
from pathlib import Path

MAX_BYTES = 3 * 1024 * 1024
MAX_WORLDS = 32
MAX_TICK = 0xffffffff
KEY = re.compile(r"[A-Za-z0-9_-]{1,80}\Z")
KEYS = frozenset(("format", "size", "cells", "heat", "ticks", "history"))
CHECKPOINT_KEYS = frozenset(("random", "birth", "weather"))


class Conflict(Exception):
    def __init__(self, current):
        self.current = current


def valid_tick(value):
    return type(value) is int and 0 <= value <= MAX_TICK


def validate(raw):
    if not isinstance(raw, bytes) or not 0 < len(raw) <= MAX_BYTES:
        raise ValueError("snapshot size")
    try:
        obj = json.loads(raw.decode("utf-8"), parse_constant=lambda _: None)
    except (ValueError, RecursionError) as exc:
        raise ValueError("invalid JSON") from exc
    if not isinstance(obj, dict) or not KEYS <= obj.keys() or not obj.keys() <= (KEYS | CHECKPOINT_KEYS):
        raise ValueError("snapshot fields")
    size = obj["size"]
    if type(size) is not int or size not in (300, 450) or type(obj["format"]) is not int or obj["format"] != 5:
        raise ValueError("unsupported snapshot version or size")
    fields = [("cells", 4), ("heat", 2)]
    if "birth" in obj:
        fields.append(("birth", 2))
    if "random" in obj:
        checkpoint = obj["random"]
        if (not isinstance(checkpoint, list) or len(checkpoint) != 3 or
                not all(map(valid_tick, checkpoint)) or checkpoint[2] > 254 or checkpoint[2] % 2):
            raise ValueError("invalid random checkpoint")
    if "weather" in obj:
        state = obj["weather"]
        n_blocks = ((size + 15) // 16) ** 2
        def integer(v, low, high):
            return type(v) is int and low <= v <= high
        if (not isinstance(state, list) or len(state) != 4 + n_blocks * 6 or
                not integer(state[0], 1, 1) or not integer(state[1], 0, size * size * 8) or
                not integer(state[2], 0, state[1]) or not integer(state[3], 0, size * size)):
            raise ValueError("invalid weather checkpoint")
        limits = ((0,100),(0,100),(-80,80),(-80,80),(0,256),(0,16))
        for i, n in enumerate(state[4:]):
            if not integer(n, *limits[i % 6]):
                raise ValueError("invalid weather block")
    for key, stride in fields:
        data = obj[key]
        if not isinstance(data, str) or len(data) != 4 * ((size * size * stride + 2) // 3):
            raise ValueError(f"{key} length")
        try:
            if len(base64.b64decode(data, validate=True)) != size * size * stride:
                raise ValueError(f"{key} byte length")
        except binascii.Error as exc:
            raise ValueError(f"{key} encoding") from exc
    if not valid_tick(obj["ticks"]):
        raise ValueError("invalid ticks")
    if not isinstance(obj["history"], list) or len(obj["history"]) > 240:
        raise ValueError("invalid history")
    tick = -1
    for row in obj["history"]:
        if not isinstance(row, list) or len(row) != 8 or not all(map(valid_tick, row)) or not tick < row[0] <= obj["ticks"]:
            raise ValueError("invalid observation sample")
        tick = row[0]
    # The game keeps responsibility for full species/observation validation.
    return obj["format"], size


class WorldStore:
    def __init__(self, path: Path):
        self.path = path
        with self.session() as db:
            db.execute("""CREATE TABLE IF NOT EXISTS worlds(
                id TEXT PRIMARY KEY, name TEXT NOT NULL, rev INTEGER NOT NULL,
                updated INTEGER NOT NULL, format INTEGER NOT NULL, size INTEGER NOT NULL,
                raw BLOB NOT NULL, previous BLOB
            )""")

    def connect(self):
        return sqlite3.connect(self.path, timeout=5)

    @contextmanager
    def session(self):
        """One connection per operation, committed and closed.

        `with sqlite3.connect(...)` only ends the transaction; the handle stays
        open, which locks the database file on Windows and leaks descriptors on
        any platform.
        """
        db = self.connect()
        try:
            with db:
                yield db
        finally:
            db.close()

    @staticmethod
    def key(world_id):
        if not isinstance(world_id, str) or not KEY.fullmatch(world_id):
            raise ValueError("invalid id")
        return world_id

    def put(self, world_id, name, raw, expected):
        key = self.key(world_id)
        if not isinstance(name, str) or not (1 <= len(name.strip()) <= 80) or any(ord(c) < 32 for c in name):
            raise ValueError("invalid world title")
        if type(expected) is not int or expected < 0:
            raise ValueError("missing cloud revision")
        version, size = validate(raw)
        with self.session() as db:
            db.execute("BEGIN IMMEDIATE")
            prior = db.execute("SELECT rev, raw FROM worlds WHERE id=?", (key,)).fetchone()
            live = prior[0] if prior else 0
            if live != expected:
                raise Conflict(live)
            if prior:
                old_keys = CHECKPOINT_KEYS.intersection(json.loads(prior[1]))
                if old_keys and not old_keys.issubset(json.loads(raw)):
                    # A stale client may not strip already-known simulation
                    # state. Preserve the old world and let the user restore it.
                    raise Conflict(live)

            if not prior and db.execute("SELECT count(*) FROM worlds").fetchone()[0] >= MAX_WORLDS:
                raise ValueError("storage limit")
            next_revision = live + 1
            db.execute("""INSERT INTO worlds(id,name,rev,updated,format,size,raw,previous)
                VALUES(?,?,?,?,?,?,?,?)
                ON CONFLICT(id) DO UPDATE SET name=excluded.name,rev=excluded.rev,
                updated=excluded.updated,format=excluded.format,size=excluded.size,
                raw=excluded.raw,previous=excluded.previous""",
                (key, name.strip(), next_revision, int(time.time()), version, size, raw, prior[1] if prior else None))
        return next_revision

    def list(self):
        with self.session() as db:
            return db.execute("SELECT id,name,rev,updated,format,size FROM worlds ORDER BY updated DESC,id").fetchall()

    def get(self, world_id):
        with self.session() as db:
            return db.execute("SELECT rev,raw FROM worlds WHERE id=?", (self.key(world_id),)).fetchone()

    def backup(self, world_id):
        with self.session() as db:
            row = db.execute("SELECT previous FROM worlds WHERE id=?", (self.key(world_id),)).fetchone()
        return row[0] if row else None
