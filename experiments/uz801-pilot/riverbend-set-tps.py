#!/usr/bin/python3
"""Set only the local Riverbend rate, as the authenticated root operator."""
import os
import pathlib
import re
import secrets
import stat
import sys

PATH = pathlib.Path("/etc/dot-riverbend-observer")
def main():
    if os.geteuid() != 0 or len(sys.argv) != 2 or not re.fullmatch(r"(?:[5-9]|[12][0-9]|30)", sys.argv[1]):
        raise SystemExit("usage: sudo riverbend-set-tps <5..30>")
    for parent in (PATH, *PATH.parents):
        s = parent.lstat()
        if not stat.S_ISDIR(s.st_mode) or s.st_uid != 0 or s.st_mode & 0o022:
            raise SystemExit("unsafe control directory; leaving rate unchanged")
    dfd = os.open(PATH, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    name = ".tps-" + secrets.token_hex(12)
    try:
        fd = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=dfd)
        try:
            with os.fdopen(fd, "wb") as f:
                f.write(sys.argv[1].encode("ascii") + b"\n")
                f.flush()
                os.fchmod(f.fileno(), 0o644)
                os.fsync(f.fileno())
            os.replace(name, "tps", src_dir_fd=dfd, dst_dir_fd=dfd)
            os.fsync(dfd)
        finally:
            try:
                os.unlink(name, dir_fd=dfd)
            except FileNotFoundError:
                pass
    finally:
        os.close(dfd)
    print("Requested Riverbend TPS:", sys.argv[1])
if __name__ == "__main__":
    main()
