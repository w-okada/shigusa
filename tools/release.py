"""Validate release metadata, sync versions, and stage GitHub Release assets."""

import argparse
import hashlib
import json
import re
import shutil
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
    guides = [root / "sdk/typescript/README.md", root / "docs/sdk.html"]
    for path in [*guides, *sorted(root.glob("docs/i18n/*/sdk.md"))]:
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


def stage_assets(tag, version, source, output):
    """Give only the expected builds stable names for releases/latest/download."""
    if tag != f"v{version}":
        raise ValueError(f"Expected tag v{version}, got {tag}")
    files = {
        f"shigusa-{tag}-{platform}.tar.gz": f"shigusa-{platform}.tar.gz"
        for platform in ("linux-x64", "linux-arm64", "macos-x64", "macos-arm64")
    }
    files[f"shigusa-{tag}-windows-x64.zip"] = "shigusa-windows-x64.zip"
    files[f"shigusa-client-{version}.tgz"] = "shigusa-client.tgz"
    for name in files:
        path = source / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Missing or invalid release asset: {name}")

    output.mkdir()
    checksums = []
    for name, stable in files.items():
        target = output / stable
        shutil.copyfile(source / name, target)
        with target.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        checksums.append(f"{digest}  {stable}\n")
    (output / "SHA256SUMS").write_text("".join(checksums), encoding="ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--sync", action="store_true", help="apply release.json version"
    )
    mode.add_argument(
        "--stage-assets", metavar="TAG", help="prepare artifacts/ for release in dist/"
    )
    args = parser.parse_args()
    release = load_release()
    sync_version(release["version"], write=args.sync)
    if args.stage_assets is not None:
        stage_assets(args.stage_assets, release["version"], ROOT / "artifacts", ROOT / "dist")
    print(f"Shigusa v{release['version']} ({len(release['characters'])} characters)")
