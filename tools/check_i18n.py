"""Check the embedded viewer, offline SDK reference and translated guides.

Edit viewer strings in server/static/locales/<tag>.json. SDK reference
paragraphs use data-msg IDs in docs/sdk.html and entries in sdk-locales.js.
Numbered placeholders in the reference refer to the original inline elements.
The four English Markdown files are listed in PAGES. Other languages live
in docs/i18n/<tag>/. Keep code, links and named anchors in sync.

After reviewing translations for changed sources, run
python3 tools/check_i18n.py --record and commit docs/translation-sources.json.
Run without arguments to perform the same read-only checks as CI.
"""

import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STATIC = ROOT / "server/static"
DOCS = ROOT / "docs"
LANGUAGES = [
    "en",
    "ja",
    "zh-Hans",
    "zh-Hant",
    "ko",
    "es",
    "pt-BR",
    "fr",
    "de",
    "it",
    "ru",
    "ar",
    "hi",
    "id",
    "ms",
    "bn",
]
PAGES = {
    "README.md": "README.md",
    "guide.md": "docs/guide.md",
    "development.md": "docs/development.md",
    "sdk.md": "sdk/typescript/README.md",
}
FENCE = re.compile(r"^```.*?^```", re.MULTILINE | re.DOTALL)
errors = []


def read(path):
    return path.read_text(encoding="utf-8")


def check(condition, message):
    if not condition:
        errors.append(message)


def dictionaries(name, catalogs):
    check(set(catalogs) == set(LANGUAGES), f"{name}: wrong language set")
    base = catalogs["en"]
    for lang, entries in catalogs.items():
        where = f"{name}/{lang}"
        check(entries.keys() == base.keys(), f"{where}: {entries.keys() ^ base.keys()}")
        for key, value in entries.items():
            args = re.findall(r"\{\d+\}", value)
            expected = re.findall(r"\{\d+\}", base.get(key, ""))
            check(value.strip() and sorted(args) == sorted(expected), f"{where}: {key}")


def check_messages():
    viewer = {p.stem: json.loads(read(p)) for p in (STATIC / "locales").glob("*.json")}
    dictionaries("viewer", viewer)
    rust = read(ROOT / "server/src/server.rs").split("viewer_i18n!(")[1].split(")")[0]
    check(set(re.findall(r'"([^"]+)"', rust)) == set(viewer), "server: locale bundle")
    ui = read(STATIC / "index.html") + "".join(read(p) for p in STATIC.glob("*.js"))
    used = set(re.findall(r'(?:data-i18n[\w-]*=|\bt\()"([\w]+)"', ui))
    missing = used - viewer["en"].keys()
    check(not missing, f"viewer: unknown keys {missing}")

    # These messages are part of the current HTTP API. Changing one without
    # updating the Japanese dictionary would bypass localization in the UI.
    generation = ROOT / "server/src/generation"
    for path in [generation.with_suffix(".rs"), *generation.glob("*.rs")]:
        source = read(path).split("#[cfg(test)]")[0]
        for message in re.findall(r'"([^"\n]*[ぁ-龯][^"\n]*。)"', source):
            check(message in viewer["ja"].values(), f"{path.name}: {message}")

    sdk = json.loads(
        read(DOCS / "sdk-locales.js").split("=", 1)[1].strip().removesuffix(";")
    )
    dictionaries("sdk", sdk)
    html = read(DOCS / "sdk.html")
    used = set(re.findall(r'(?:data-msg[\w-]*="|sdkText\.)(s\d+)', html))
    check(
        used == sdk["en"].keys() - {"nativeName"},
        "SDK reference: missing or unused keys",
    )
    for lang in LANGUAGES:
        check(
            viewer[lang]["nativeName"] == sdk[lang]["nativeName"],
            f"{lang}: language name",
        )
    return viewer, sdk


def page(lang, file):
    return ROOT / PAGES[file] if lang == "en" else DOCS / "i18n" / lang / file


def literals(source):
    return Counter(re.findall(r"`[^`\n]+`", FENCE.sub("", source)))


def check_pages():
    for file in PAGES:
        base = read(page("en", file))
        for lang in LANGUAGES:
            path = page(lang, file)
            text = read(path)
            name = str(path.relative_to(ROOT))
            check(
                FENCE.findall(text) == FENCE.findall(base),
                f"{name}: changed code sample",
            )

            check(literals(text) == literals(base), f"{name}: changed inline code")
            links = r"https?://[^)\s`]+"
            check(
                Counter(re.findall(links, text)) == Counter(re.findall(links, base)),
                f"{name}: external links",
            )
            check(text.count("**") % 2 == 0, f"{name}: unbalanced emphasis")
            check(text.count("](#") == base.count("](#"), f"{name}: section links")
            check(
                re.findall("^#+ ", text, re.MULTILINE)
                == re.findall("^#+ ", base, re.MULTILINE),
                f"{name}: headings",
            )
            if file == "README.md":
                check(
                    "![" in text and text.count("/releases/latest/download/") == 6,
                    f"{name}: screenshot or downloads",
                )
            nav = text.splitlines()[2]
            destinations = set()
            for href in re.findall(r"\]\(([^)]+)\)", FENCE.sub("", text)):
                if href.startswith(("https://", "http://")):
                    continue
                relative, _, fragment = href.partition("#")
                target = (
                    (path.parent / relative.split("?")[0]).resolve()
                    if relative
                    else path
                )
                if href in nav:
                    destinations.add(target)
                check(target.exists(), f"{name}: missing {href}")
                if fragment and target.is_file():
                    check(
                        f'id="{fragment}"' in read(target),
                        f"{name}: broken anchor {href}",
                    )
            expected = {page(other, file) for other in LANGUAGES if other != lang}
            check(expected <= destinations, f"{name}: language navigation")


def check_sources(viewer, sdk):
    # Prose-only edits may leave all links and message IDs intact. Keep the
    # reviewed source digests separate from the translated files so updating
    # wording in one translation does not invalidate the others.
    sources = {name: read(ROOT / path) for name, path in PAGES.items()}
    sources["sdk.html"] = read(DOCS / "sdk.html")
    for lang in ("en", "ja"):
        sources[f"viewer.{lang}"] = json.dumps(viewer[lang], sort_keys=True)
        sources[f"sdk.{lang}"] = json.dumps(sdk[lang], sort_keys=True)
    digests = {}
    for name, text in sources.items():
        text = re.sub(
            r'(shigusa-client-|class="version">v)\d+\.\d+\.\d+', r"\1VERSION", text
        )
        digests[name] = hashlib.sha256(text.encode()).hexdigest()
    manifest = DOCS / "translation-sources.json"
    if sys.argv[1:] == ["--record"] and not errors:
        manifest.write_text(json.dumps(digests, indent=2) + "\n", encoding="utf-8")
    previous = json.loads(read(manifest))
    for name, digest in digests.items():
        check(
            previous.get(name) == digest,
            f"{name} changed. Review translations, then run python3 tools/check_i18n.py --record",
        )


def main():
    viewer, sdk = check_messages()
    check_pages()
    if not errors:
        check_sources(viewer, sdk)
    if errors:
        sys.exit("\n".join(errors))
    print(
        f"Checked {len(LANGUAGES)} languages, {len(viewer['en'])} viewer entries, "
        f"{len(sdk['en'])} SDK entries and {len(LANGUAGES) * len(PAGES)} documents."
    )


if __name__ == "__main__":
    main()
