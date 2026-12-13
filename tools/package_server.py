"""Package a release binary with just the tracked sample avatar and notices."""

import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
SAMPLE = "server/assets/generated-32fbbce5a422e01ff530b4c51b9edde5"


def collect(directory, executable):
    shutil.copy2(executable, directory)
    shutil.copy2(ROOT / "README.md", directory)
    files = subprocess.check_output(["git", "ls-files", "-z", "--", SAMPLE], cwd=ROOT)
    for name in files.decode().split("\0"):
        if name:
            target = directory / Path(name).relative_to("server")
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, target)
    if not (directory / Path(SAMPLE).relative_to("server") / "avatar.json").exists():
        raise RuntimeError("Missing bundled avatar")

    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT
    ))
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
    platform = sys.argv[1]
    windows = platform.startswith("windows-")
    binary = ROOT / "server/target/release" / ("shigusa.exe" if windows else "shigusa")
    with TemporaryDirectory() as tmp:
        collect(Path(tmp), binary)
        archive = shutil.make_archive(f"shigusa-{platform}", "zip" if windows else "gztar", tmp)
        print(archive)
