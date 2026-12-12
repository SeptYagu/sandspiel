"""Single-owner loopback API. Run behind a same-origin HTTPS reverse proxy."""
import argparse
from collections import deque
from contextlib import contextmanager
import getpass
import hashlib
from http import HTTPStatus, cookies
from http.server import BaseHTTPRequestHandler, HTTPServer
import hmac
import json
import os
from pathlib import Path
import re
import secrets
import sqlite3
import time
from urllib.parse import urlsplit

from store import MAX_BYTES, Conflict, WorldStore

COOKIE = "__Secure-sandworld"
PREFIX = "/save-api/"
TTL = 14 * 86400
ITERATIONS = 600_000
TOKEN = re.compile(r"[A-Za-z0-9_-]{43}\Z")


def digest(password, salt):
    return hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), salt, ITERATIONS)


def setup(directory):
    directory.mkdir(parents=True, exist_ok=True, mode=0o700)
    password = getpass.getpass("Choose a dedicated cloud-save password (12+ characters): ")
    if len(password) < 12 or len(password.encode()) > 256:
        raise SystemExit("Password must be at least 12 characters and at most 256 bytes.")
    if password != getpass.getpass("Repeat password: "):
        raise SystemExit("Passwords differ.")
    salt = secrets.token_bytes(24)
    fd = os.open(directory / "password.json", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w") as stream:
        json.dump({"salt": salt.hex(), "digest": digest(password, salt).hex()}, stream)


class Sessions:
    def __init__(self, path):
        self.path = path
        with self.session() as db:
            db.execute("CREATE TABLE IF NOT EXISTS sessions(key TEXT PRIMARY KEY, expires INTEGER NOT NULL)")

    def connect(self):
        return sqlite3.connect(self.path, timeout=3)

    @contextmanager
    def session(self):
        """Commit and close, so the session database is never left locked."""
        db = self.connect()
        try:
            with db:
                yield db
        finally:
            db.close()

    @staticmethod
    def key(token):
        return hashlib.sha256(token.encode("ascii")).hexdigest()

    def create(self):
        token = secrets.token_urlsafe(32)
        now = int(time.time())
        with self.session() as db:
            db.execute("DELETE FROM sessions WHERE expires <= ?", (now,))
            db.execute("INSERT INTO sessions VALUES(?,?)", (self.key(token), now + TTL))
        return token

    def valid(self, token):
        if not token or not TOKEN.fullmatch(token):
            return False
        with self.session() as db:
            return db.execute("SELECT 1 FROM sessions WHERE key=? AND expires>?",
                (self.key(token), int(time.time()))).fetchone() is not None

    def revoke(self, token):
        if token and TOKEN.fullmatch(token):
            with self.session() as db:
                db.execute("DELETE FROM sessions WHERE key=?", (self.key(token),))


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = "SandSave"
    sys_version = ""

    def log_message(self, _format, *_args):
        # Don't log passwords, session IDs, worlds, or user data.
        pass

    def setup(self):
        self.request.settimeout(8)
        super().setup()

    def reply(self, status, obj=None, cookie=None, revision=None):
        raw = b"" if obj is None else json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Cache-Control", "private, no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Connection", "close")
        self.send_header("Content-Length", str(len(raw)))
        if cookie is not None:
            age = TTL if cookie else 0
            self.send_header("Set-Cookie", f"{COOKIE}={cookie}; Path={PREFIX}; Secure; HttpOnly; SameSite=Strict; Max-Age={age}")
        if revision is not None:
            self.send_header("ETag", f'"{revision}"')
        if status == 429:
            self.send_header("Retry-After", "30")
        self.end_headers()
        self.close_connection = True
        if raw:
            self.wfile.write(raw)

    def token(self):
        try:
            jar = cookies.SimpleCookie()
            jar.load(self.headers.get("Cookie", ""))
            return jar[COOKIE].value if COOKIE in jar else None
        except cookies.CookieError:
            return None

    def body(self, size):
        if self.headers.get_content_type() != "application/json" or self.headers.get("Transfer-Encoding"):
            raise ValueError
        length = self.headers.get_all("Content-Length", [])
        if len(length) != 1 or not length[0].isascii() or not length[0].isdigit() or len(length[0]) > 8:
            raise ValueError
        n = int(length[0])
        if not 0 < n <= size:
            raise ValueError
        raw = self.rfile.read(n)
        if len(raw) != n:
            raise ValueError
        return json.loads(raw.decode("utf-8"), parse_constant=lambda _: None)

    def route(self, method):
        host = self.headers.get_all("Host", [])
        if host != [self.server.host]:
            return self.reply(421, {"error": "unknown_host"})
        if method != "GET" and self.headers.get_all("Origin", []) != [self.server.origin]:
            return self.reply(403, {"error": "wrong_origin"})
        path = self.path
        token = self.token()
        if path == PREFIX + "session" and method == "GET":
            return self.reply(200, {"authenticated": self.server.sessions.valid(token), "checkpoint": 2})
        if path == PREFIX + "session" and method == "POST":
            now = time.monotonic()
            attempts = self.server.attempts
            while attempts and attempts[0] <= now - 30:
                attempts.popleft()
            if len(attempts) >= 6:
                return self.reply(429, {"error": "try_again_later"})
            body = self.body(1500)
            password = body.get("password") if isinstance(body, dict) else None
            if not isinstance(password, str) or not 1 <= len(password.encode("utf-8")) <= 256:
                raise ValueError
            attempts.append(now)
            if not hmac.compare_digest(digest(password, self.server.salt), self.server.verifier):
                return self.reply(401, {"error": "wrong_password"})
            attempts.clear()
            self.server.sessions.revoke(token)
            return self.reply(200, {"authenticated": True}, cookie=self.server.sessions.create())
        if not self.server.sessions.valid(token):
            return self.reply(401, {"error": "sign_in_required"})
        if path == PREFIX + "session" and method == "DELETE":
            self.server.sessions.revoke(token)
            return self.reply(204, cookie="")
        worlds = PREFIX + "worlds"
        if path == worlds and method == "GET":
            columns = ("id", "name", "revision", "updatedAt", "format", "size")
            return self.reply(200, {"worlds": [dict(zip(columns,row)) for row in self.server.store.list()]})
        if path.startswith(worlds + "/"):
            world_id = self.server.store.key(path[len(worlds)+1:])
            if method == "GET":
                row = self.server.store.get(world_id)
                if row is None:
                    return self.reply(404, {"error": "world_not_found"})
                rev, payload = row
                return self.reply(200, {"revision": rev, "snapshot": json.loads(payload)}, revision=rev)
            if method == "PUT":
                envelope = self.body(MAX_BYTES + 2048)
                if not isinstance(envelope, dict) or set(envelope) != {"name","snapshot","expectedRevision"}:
                    raise ValueError
                raw = json.dumps(envelope["snapshot"], separators=(",", ":"), ensure_ascii=False).encode()
                rev = self.server.store.put(world_id, envelope["name"], raw, envelope["expectedRevision"])
                return self.reply(200, {"revision": rev}, revision=rev)
        return self.reply(404, {"error": "not_found"})

    def dispatch(self, method):
        try:
            self.route(method)
        except Conflict as exc:
            self.reply(409, {"error":"version_conflict","currentRevision":exc.current})
        except (ValueError, TypeError, UnicodeError, RecursionError):
            self.reply(400, {"error":"invalid_request"})
        except sqlite3.Error:
            self.reply(503, {"error":"retry"})
        except (TimeoutError, ConnectionError):
            self.close_connection = True

    def do_GET(self): self.dispatch("GET")
    def do_POST(self): self.dispatch("POST")
    def do_PUT(self): self.dispatch("PUT")
    def do_DELETE(self): self.dispatch("DELETE")


def make_server(directory, origin, port):
    parts = urlsplit(origin)
    if not parts.netloc or parts.path or parts.query or parts.fragment or parts.username:
        raise ValueError("origin must be a bare hostname and scheme")
    cfg = json.loads((directory / "password.json").read_text())
    server = HTTPServer(("127.0.0.1", port), Handler)
    server.origin = origin
    server.host = parts.netloc
    server.attempts = deque()
    server.salt = bytes.fromhex(cfg["salt"])
    server.verifier = bytes.fromhex(cfg["digest"])
    server.sessions = Sessions(directory / "sessions.db")
    server.store = WorldStore(directory / "worlds.db")
    return server


def main():
    p = argparse.ArgumentParser()
    p.add_argument("action", choices=("init","serve"))
    p.add_argument("--directory", type=Path, required=True)
    p.add_argument("--origin")
    p.add_argument("--port", default=18792, type=int)
    a = p.parse_args()
    os.umask(0o077)
    if a.action == "init":
        setup(a.directory)
    else:
        if not a.origin or urlsplit(a.origin).scheme != "https":
            raise SystemExit("HTTPS public origin is required.")
        with make_server(a.directory, a.origin, a.port) as server:
            server.serve_forever()

if __name__ == "__main__":
    main()
