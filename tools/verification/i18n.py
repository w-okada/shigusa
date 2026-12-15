# /// script
# requires-python = ">=3.11"
# dependencies = ["playwright"]
# ///
"""Check language switching with two live streams and the offline SDK guide."""

import argparse
import json
import os
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]


def run(browser, url):
    errors = []
    page = browser.new_page(locale="zh-TW")
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto(url)
    page.wait_for_selector("#metrics strong")
    assert page.input_value("#language") == "zh-Hant"
    page.click("#addTile")
    page.wait_for_function("panes.length === 2 && panes.every(p => p.ready)")
    page.evaluate("window.sockets = panes.map(p => p.ws)")
    names = page.locator(".tileName").all_text_contents()
    locales = sorted((ROOT / "server/static/locales").glob("*.json"))
    for file in locales:
        lang = file.stem
        labels = json.loads(file.read_text(encoding="utf-8"))
        page.select_option("#language", lang)
        assert page.locator("html").get_attribute("lang") == lang
        assert page.locator("html").get_attribute("dir") == (
            "rtl" if lang == "ar" else "ltr"
        )
        assert page.inner_text("#createCharacter") == labels["create"]
        assert page.inner_text("#startGeneration") == labels["start"]
        assert page.inner_text("#qualityTitle") == labels["review"]
        assert page.locator(".tileName").all_text_contents() == names
        assert page.evaluate(
            "sockets.every((ws, i) => panes[i].ws === ws && ws.readyState === 1)"
        )
        assert (
            page.evaluate('apiMessage("生成用コードを確認してください。")')
            == labels["checkCode"]
        )
        for width in [375, 1280]:
            page.set_viewport_size({"width": width, "height": 840})
            assert page.evaluate(
                "document.documentElement.scrollWidth <= innerWidth"
            ), lang
    page.reload()
    assert page.input_value("#language") == locales[-1].stem
    page.close()

    page = browser.new_page(locale="pl-PL")
    page.on("pageerror", lambda error: errors.append(str(error)))
    guide = (ROOT / "docs/sdk.html").as_uri()
    page.goto(guide)
    assert page.input_value("#language") == "en"
    samples = page.locator("pre code").all_text_contents()
    assert samples
    for file in locales:
        page.goto(guide + "?lang=" + file.stem)
        assert page.input_value("#language") == file.stem
        assert page.locator("pre code").all_text_contents() == samples
        page.fill("#search", "connect")
        assert page.locator("#results a").count()
    page.close()
    assert not errors, errors
    print(f"Verified viewer and SDK reference in {len(locales)} languages.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://127.0.0.1:8090/")
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        run(browser, parser.parse_args().url)
        browser.close()
