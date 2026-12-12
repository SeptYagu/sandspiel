"""Run the private save service alone, with a throwaway password, for local tests.

The game-side acceptance test (test_game.mjs) owns the static front and the
/save-api/ proxy; this only starts the API on loopback. Local use only.
"""
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import service  # noqa: E402

PASSWORD = "isolated local test password"


def prepare(state):
    state.mkdir(parents=True, exist_ok=True)
    path = state / "password.json"
    if not path.exists():
        salt = b"isolated local test salt"
        path.write_text(json.dumps({
            "salt": salt.hex(),
            "digest": hashlib.pbkdf2_hmac("sha256", PASSWORD.encode(), salt, 600_000).hex(),
        }))


def main():
    state, origin, port = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
    prepare(state)
    print("ready", flush=True)
    service.make_server(state, origin, port).serve_forever()


if __name__ == "__main__":
    main()
