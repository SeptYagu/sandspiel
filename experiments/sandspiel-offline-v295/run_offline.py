#!/usr/bin/env python3
"""Serve only the bundled, verified public Sandspiel files over loopback."""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import mimetypes
from pathlib import Path, PurePosixPath
import re
import sys
from urllib.parse import unquote, urlsplit
import webbrowser

HOST = "127.0.0.1"
PORT = 17895
ORIGIN = f"http://{HOST}:{PORT}"
SOURCE = "3cae74d1886f17a5aa2c2f352f0f632be2ef39f4"
DIST = "322196ebed9f72fae5ceaeb8caca32b70fe46a3e"
TREE = "fed6652054a0f9477d45b135d1f3d959429c6e8d"
VERSION = "v0.1.295"
FILES = 55
CSP = (
    "default-src 'self'; "
    # The immutable published regl renderer builds draw commands with Function.
    # Permit its dynamic generation, but never permit inline script tags or
    # off-origin scripts/connections; only the fixed 55 verified files exist.
    "script-src 'self' 'unsafe-eval'; "
    "worker-src 'self' blob:; connect-src 'self'; "
    "style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; "
    "font-src 'self' data:; media-src 'self' blob:; "
    "object-src 'none'; frame-src 'none'; frame-ancestors 'none'; base-uri 'self'"
)
MIME = {
    ".js": "text/javascript; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".html": "text/html; charset=utf-8",
    ".json": "application/json; charset=utf-8",
    ".wasm": "application/wasm",
    ".svg": "image/svg+xml",
}
HEX256 = re.compile(r"^[0-9a-f]{64}$")
HEX1 = re.compile(r"^[0-9a-f]{40}$")

def safe_rel(p):
    if not isinstance(p, str) or "\\" in p or any(c in p for c in '%?#:*|<>"\x00'):
        return False
    parsed = PurePosixPath(p)
    return p not in ("", ".") and not parsed.is_absolute() and ".." not in parsed.parts and str(parsed) == p

def blob_id(payload):
    return hashlib.sha1(("blob " + str(len(payload)) + "\x00").encode() + payload).hexdigest()

def asset_tree(entries):
    """Git tree identity of the expected regular public files, not a claimed manifest ID."""
    folder = {}
    for name, blob in entries.items():
        node = folder
        parts = PurePosixPath(name).parts
        for segment in parts[:-1]:
            child = node.setdefault(segment, {})
            if not isinstance(child, dict):
                raise ValueError("Cache file/directory name conflict: " + name)
            node = child
        if parts[-1] in node:
            raise ValueError("Duplicate cache file/directory name: " + name)
        node[parts[-1]] = blob

    def fold(node):
        raw = b""
        for name, child in sorted(node.items(), key=lambda row: row[0].encode("utf-8") + (b"/" if isinstance(row[1], dict) else b"")):
            directory = isinstance(child, dict)
            mode = b"40000" if directory else b"100644"
            digest = fold(child) if directory else child
            raw += mode + b" " + name.encode("utf-8") + b"\x00" + bytes.fromhex(digest)
        return hashlib.sha1(f"tree {len(raw)}\x00".encode() + raw).hexdigest()

    return fold(folder)

def verify(root):
    meta = json.loads((root / "offline-manifest.json").read_bytes())
    if (meta.get("schema"), meta.get("version"), meta.get("source"), meta.get("dist"), meta.get("tree")) != (1, VERSION, SOURCE, DIST, TREE):
        raise ValueError("Manifest does not match this offline release / 清单版本不匹配")
    files = meta.get("assets")
    if not isinstance(files, dict) or len(files) != FILES or "index.html" not in files:
        raise ValueError("Unexpected file list / 文件清单异常")
    site = root / "site"
    if not site.is_dir() or site.is_symlink():
        raise ValueError("Missing or invalid game directory / 游戏目录不合法")
    output = {}
    identities = {}
    for name, entry in files.items():
        if not safe_rel(name) or not isinstance(entry, dict):
            raise ValueError("Invalid static path / 静态路径不合法")
        p = site / name
        if p.resolve() != site.resolve() / name or p.is_symlink() or not p.is_file():
            raise ValueError("Missing or invalid bundled file: " + name)
        want = entry.get("sha256")
        if not isinstance(want, str) or not HEX256.fullmatch(want):
            raise ValueError("Invalid package checksum: " + name)
        git = entry.get("git_blob")
        if not isinstance(git, str) or not HEX1.fullmatch(git):
            raise ValueError("Invalid package Git identity: " + name)
        length = entry.get("bytes")
        if type(length) is not int or not 0 <= length <= 10 * 1024 * 1024 or p.stat().st_size != length:
            raise ValueError("Invalid package file length: " + name)
        content = p.read_bytes()
        if (hashlib.sha256(content).hexdigest(), blob_id(content)) != (want, git):
            raise ValueError("File checksum mismatch / 文件校验不匹配: " + name)
        output[name] = content
        identities[name] = git
    if asset_tree(identities) != TREE:
        raise ValueError("Pinned Git tree mismatch / 发布文件树不匹配")
    if output.get("build-commit.txt", b"").strip() != SOURCE.encode() or SOURCE.encode() not in output["index.html"]:
        raise ValueError("Published version marker does not match / 公网构建标记不匹配")
    return output

def handler(assets):
    class StaticOnly(BaseHTTPRequestHandler):
        server_version = "SandspielOffline"
        sys_version = ""

        def serve(self, send_body):
            if self.headers.get("Host") != f"{HOST}:{PORT}":
                self.send_error(400, "Loopback Host required")
                return
            try:
                u = urlsplit(self.path)
                if u.scheme or u.netloc or not u.path.startswith("/") or u.path.startswith("//"):
                    raise ValueError("Invalid URL")
                name = "index.html" if u.path == "/" else unquote(u.path[1:], errors="strict")
            except (UnicodeError, ValueError):
                self.send_error(400, "Invalid static path")
                return
            if not safe_rel(name) or name not in assets:
                self.send_error(404, "Not a bundled game asset")
                return
            body = assets[name]
            self.send_response(200)
            ext = PurePosixPath(name).suffix
            self.send_header("Content-Type", MIME.get(ext) or mimetypes.guess_type(name)[0] or "application/octet-stream")
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Security-Policy", CSP)
            self.send_header("Referrer-Policy", "no-referrer")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Cross-Origin-Resource-Policy", "same-origin")
            self.end_headers()
            if send_body:
                self.wfile.write(body)

        def do_GET(self):
            self.serve(True)

        def do_HEAD(self):
            self.serve(False)

        def do_POST(self):
            self.send_error(405, "Offline server only serves static game files")

        do_PUT = do_PATCH = do_DELETE = do_POST

        def log_message(self, *_args):
            # No request URLs, query strings, world IDs or user data on disk.
            return

    return StaticOnly

def main():
    parser = argparse.ArgumentParser(description="Sandspiel desktop offline / 沙盒离线版")
    parser.add_argument("--verify", action="store_true", help="verify files only")
    parser.add_argument("--no-browser", action="store_true", help="print the URL without opening a browser")
    args = parser.parse_args()
    try:
        assets = verify(Path(__file__).resolve().parent)
        print(f"VERIFIED {VERSION} {SOURCE} {len(assets)}", flush=True)
        if args.verify:
            return 0
        with ThreadingHTTPServer((HOST, PORT), handler(assets)) as server:
            print(f"OPEN {ORIGIN}/   Close with Ctrl+C / 按 Ctrl+C 停止", flush=True)
            if not args.no_browser:
                webbrowser.open(ORIGIN + "/")
            server.serve_forever()
    except KeyboardInterrupt:
        print("Stopped / 已停止")
    except (OSError, ValueError) as e:
        print(f"Cannot start offline Sandspiel / 无法启动离线沙盒: {e}", file=sys.stderr)
        return 1
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
