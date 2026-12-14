"""Check release.json or sync its version to manifests, locks and install examples."""

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}"


def load_release(root=ROOT):
    config = json.loads((root / "release.json").read_text(encoding="utf-8"))
    version = config["version"]
    if not isinstance(version, str) or not re.fullmatch(VERSION, version):
        raise ValueError("release.json: expected version X.Y.Z")
    ids = config["characters"]
    if (
        not isinstance(ids, list)
        or not ids
        or not all(isinstance(key, str) and re.fullmatch(r"[\w-]+", key) for key in ids)
    ):
        raise ValueError(
            "release.json: expected a non-empty list of character directory names"
        )
    if len(ids) != len(set(ids)):
        raise ValueError("release.json: duplicate character")
    return config


# Match only Shigusa's own fields, never dependency versions or wire formats.
FIELDS = {
    "Cargo.toml": (r'^\[workspace\.package\]\nversion = "', 1),
    "Cargo.lock": (r'^name = "shigusa(?:-core|-wasm)?"\nversion = "', 3),
    "tools/shigusa-gen/pyproject.toml": (r'^name = "shigusa-gen"\nversion = "', 1),
    "tools/shigusa-gen/uv.lock": (r'^name = "shigusa-gen"\nversion = "', 1),
    "sdk/typescript/package.json": (r'"name": "@shigusa/client",\n +"version": "', 1),
    "sdk/typescript/package-lock.json": (
        r'"name": "@shigusa/client",\n +"version": "',
        2,
    ),
}


def sync_version(version, *, write=False, root=ROOT):
    changes = {}
    for name, (prefix, count) in FIELDS.items():
        path = root / name
        old = path.read_text(encoding="utf-8")
        new, matches = re.subn(
            f'({prefix}){VERSION}(?=")', rf"\g<1>{version}", old, flags=re.MULTILINE
        )
        if matches != count:
            raise ValueError(
                f"{name}: expected {count} Shigusa version fields, got {matches}"
            )
        if old != new:
            changes[path] = new
    for name in ("README.md", "sdk/typescript/README.md", "docs/sdk.html"):
        path = root / name
        old = path.read_text(encoding="utf-8")
        new = re.sub(rf"(?<=shigusa-client-){VERSION}(?=\.tgz)", version, old)
        new = re.sub(rf'(?<=<div class="version">v){VERSION}(?=</div>)', version, new)
        if old != new:
            changes[path] = new
    if changes and not write:
        files = ", ".join(str(path.relative_to(root)) for path in changes)
        raise ValueError(
            f"Version mismatch in {files}. Run python3 tools/release.py --sync"
        )
    for path, new in changes.items():
        path.write_text(new, encoding="utf-8")
        print("Updated", path.relative_to(root))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--sync", action="store_true", help="apply release.json version"
    )
    args = parser.parse_args()
    release = load_release()
    sync_version(release["version"], write=args.sync)
    print(f"Shigusa v{release['version']} ({len(release['characters'])} characters)")
