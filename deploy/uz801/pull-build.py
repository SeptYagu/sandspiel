#!/usr/bin/env python3
"""Pull verified, prebuilt Sandspiel snapshots; never compile or execute repo code on UZ801."""
import os
import pathlib
import re
import shutil
import subprocess
import tempfile
from html.parser import HTMLParser

STATE = pathlib.Path("/var/lib/uz801-sandspiel")
SITE = pathlib.Path("/srv/uz801-sandspiel")
REPO = STATE / "repo"
RELEASES = SITE / "releases"
CURRENT = SITE / "current"
REMOTE = "https://github.com/SeptYagu/sandspiel.git"
BRANCH = "refs/heads/uz801-dist"
ENV = dict(os.environ, GIT_TERMINAL_PROMPT="0")

def run(*args, **kwargs):
    return subprocess.run(args, check=True, env=ENV, timeout=90, **kwargs)

def git(*args, **kwargs):
    return run("git", "-C", str(REPO), *args, **kwargs)

def output(*args):
    return git(*args, stdout=subprocess.PIPE, text=True).stdout.strip()

class ScriptSources(HTMLParser):
    def __init__(self):
        super().__init__()
        self.sources = []

    def handle_starttag(self, tag, attrs):
        if tag == "script":
            src = dict(attrs).get("src")
            if src and src.startswith("/") and not src.startswith("//"):
                self.sources.append(src)

def main():
    STATE.mkdir(parents=True, exist_ok=True)
    RELEASES.mkdir(parents=True, exist_ok=True)
    if not (REPO / ".git").exists():
        REPO.mkdir(exist_ok=True)
        git("init", "-q")
    remote = subprocess.run(["git", "ls-remote", "--exit-code", REMOTE, BRANCH],
                            env=ENV, timeout=90, stdout=subprocess.PIPE, text=True)
    if remote.returncode == 2:
        print("No successful GitHub build published yet; keeping existing site")
        return
    remote.check_returncode()
    sha = remote.stdout.split()[0]
    if not re.fullmatch(r"[a-f0-9]{40}", sha):
        raise RuntimeError("Invalid build revision")
    target = RELEASES / sha
    if CURRENT.is_symlink() and CURRENT.resolve() == target:
        print("Already deployed", sha)
        return
    git("fetch", "--quiet", "--depth=1", "--no-tags", REMOTE, BRANCH)
    if output("rev-parse", "FETCH_HEAD") != sha:
        raise RuntimeError("Build changed during fetch; retry next run")
    entries = output("ls-tree", "-r", "FETCH_HEAD").splitlines()
    total = 0
    for line in entries:
        mode, typ, obj = line.split("\t", 1)[0].split()
        name = line.split("\t", 1)[1]
        p = pathlib.PurePosixPath(name)
        if mode not in ("100644", "100755") or typ != "blob" or p.is_absolute() or any(part.startswith(".") for part in p.parts):
            raise RuntimeError("Unsafe release entry: " + name)
    if not target.exists():
        with tempfile.TemporaryDirectory(prefix=".stage-", dir=RELEASES) as tmp:
            stage = pathlib.Path(tmp) / "web"
            stage.mkdir()
            archive = pathlib.Path(tmp) / "site.tar"
            with archive.open("wb") as f:
                git("archive", "--format=tar", "FETCH_HEAD", stdout=f)
            if archive.stat().st_size > 80 * 1024 * 1024:
                raise RuntimeError("Build exceeds storage budget")
            run("tar", "-xf", str(archive), "-C", str(stage), "--no-same-owner", "--no-same-permissions")
            source = (stage / "build-commit.txt").read_text().strip()
            if not re.fullmatch(r"[a-f0-9]{40}", source):
                raise RuntimeError("Missing source revision")
            html = (stage / "index.html").read_text()
            if "world-stage" not in html or not (stage / "styles.css").is_file():
                raise RuntimeError("Unexpected site layout")
            parser = ScriptSources()
            parser.feed(html)
            scripts = parser.sources
            if not scripts or not all(".." not in pathlib.PurePosixPath(p).parts and (stage / p.lstrip("/")).is_file() for p in scripts):
                raise RuntimeError("Missing entry scripts")
            if not list(stage.rglob("*.wasm")):
                raise RuntimeError("Missing WebAssembly")
            stage.rename(target)
    link = SITE / ".current-new"
    if link.is_symlink():
        link.unlink()
    link.symlink_to(pathlib.Path("releases") / sha)
    os.replace(link, CURRENT)
    print("Published", sha, "source", (target / "build-commit.txt").read_text().strip())
    # Keep the current and one previous built release; the original deployment
    # is outside this directory and remains untouched for manual rollback.
    old = sorted((p for p in RELEASES.iterdir() if p.is_dir() and re.fullmatch(r"[a-f0-9]{40}", p.name) and p != target),
                 key=lambda p: p.stat().st_mtime, reverse=True)
    for p in old[1:]:
        shutil.rmtree(p)
    try:
        git("gc", "--prune=now", "--quiet")
    except subprocess.SubprocessError:
        pass

if __name__ == "__main__":
    main()
