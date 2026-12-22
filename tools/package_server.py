"""Package a native binary, the configured characters and third-party notices."""

import json
import posixpath
import re
import shutil
import subprocess
import sys
from pathlib import Path, PurePosixPath
from tempfile import TemporaryDirectory

from release import ROOT, load_release, sync_version


def copy_characters(root, directory, characters):
    files = subprocess.check_output(
        ["git", "ls-files", "-z", "--", "server/assets"], cwd=root
    )
    copy_character_files(root, directory, characters, set(files.decode().split("\0")))


def copy_character_files(root, directory, characters, tracked=None):
    """Select only manifest assets, including in Docker contexts without .git."""

    def copy(rel):
        src = root / rel
        if (
            (tracked is not None and rel.as_posix() not in tracked)
            or not src.is_file()
            or src.is_symlink()
        ):
            raise ValueError(f"Missing or untracked character file: {rel}")
        target = directory / rel.relative_to("server")
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, target)
        return target

    for key in characters:
        base = Path("server/assets") / key

        manifest = json.loads(copy(base / "avatar.json").read_text(encoding="utf-8"))
        copy(base / "preview.png")
        if manifest.get("portraitRig") in ("ito-v1", "ito-v2"):
            for side in ("left", "right"):
                copy(base / "parts" / f"turn_{side}.png")
                if manifest["portraitRig"] == "ito-v2":
                    copy(base / "parts" / f"turn_full_{side}.png")
        if manifest.get("portraitRig") in ("layers-v1", "keyed-v1"):
            keyed = manifest["portraitRig"] == "keyed-v1"
            if keyed:
                copy(base / "parts" / "turn_head.png")
            for layer in ("torso",) if keyed else ("face", "torso"):
                for side in ("left", "right"):
                    copy(base / "parts" / f"turn_{layer}_{side}.png")
        if not manifest.get("parts"):
            raise ValueError(f"{key}: empty avatar")
        for part in manifest["parts"]:
            image = PurePosixPath(part["image"])
            if (
                image.parent != PurePosixPath("parts")
                or image.suffix != ".png"
                or "\\" in str(image)
            ):
                raise ValueError(f"{key}: invalid part image {image}")
            copy(base / image)
        print(f"Bundled {key} ({len(manifest['parts'])} parts)")


def copy_guides(directory):
    # Keep the user guide and its images usable offline. Developer resources
    # live in the source repository, outside the standalone distribution.
    repo = "https://github.com/w-okada/shigusa/blob/master/"
    (directory / "docs").mkdir(exist_ok=True)
    shutil.copy2(ROOT / "docs/viewer.png", directory / "docs")
    guides = [ROOT / "README.md", ROOT / "docs/guide.md"]
    for locale in sorted((ROOT / "docs/i18n").iterdir()):
        if locale.is_dir():
            guides.extend([locale / "README.md", locale / "guide.md"])

    for source in guides:
        name = source.relative_to(ROOT)

        def package_link(match, name=name):
            href = match[1]
            if href.startswith(("http:", "https:", "#")):
                return match[0]
            target = posixpath.normpath(posixpath.join(name.parent.as_posix(), href))
            if target.startswith("server/assets/"):
                href = posixpath.relpath(
                    target.removeprefix("server/"), name.parent.as_posix()
                )
            elif target.split("#")[0].endswith(
                (
                    "development.md",
                    "/sdk.md",
                    "sdk/typescript/README.md",
                    "docs/docker.md",
                )
            ):
                href = repo + target
            return f"]({href})"

        text = re.sub(
            r"\]\(([^)]+)\)", package_link, source.read_text(encoding="utf-8")
        )
        (directory / name.parent).mkdir(parents=True, exist_ok=True)
        (directory / name).write_text(text, encoding="utf-8")


def collect(directory, executable, release):
    shutil.copy2(executable, directory)
    copy_guides(directory)
    shutil.copy2(ROOT / "release.json", directory)
    copy_characters(ROOT, directory, release["characters"])

    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT
        )
    )
    package = next(p for p in metadata["packages"] if p["name"] == "turbojpeg-sys")
    library = Path(package["manifest_path"]).parent / "libjpeg-turbo"
    notices = directory / "libjpeg-turbo"
    notices.mkdir()
    for name in ["LICENSE.md", "README.ijg"]:
        shutil.copy2(library / name, notices)
    (directory / "START.txt").write_text(
        "Open a terminal in this directory and run the following command.\n"
        f"./{executable.name} serve --host 127.0.0.1 --project-root .\n"
        "Open http://127.0.0.1:8090/ in a browser.\n\n"
        "This software is based in part on the work of the Independent JPEG Group.\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    release = load_release()
    version = release["version"]
    sync_version(version)
    platform = sys.argv[1]
    windows = platform.startswith("windows-")
    binary = ROOT / "server/target/release" / ("shigusa.exe" if windows else "shigusa")
    if (
        subprocess.check_output([binary, "--version"], text=True).strip()
        != f"shigusa {version}"
    ):
        raise RuntimeError("Server version mismatch. Rebuild the release binary.")
    with TemporaryDirectory() as tmp:
        collect(Path(tmp), binary, release)
        archive = shutil.make_archive(
            f"shigusa-v{version}-{platform}", "zip" if windows else "gztar", tmp
        )
        print(archive)
