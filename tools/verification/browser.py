# /// script
# requires-python = ">=3.11"
# dependencies = ["playwright"]
# ///
"""Exercise a local viewer and capture the 10.8 visual checks."""

import argparse
import os
from pathlib import Path

from playwright.sync_api import sync_playwright


def run(page, url, out):
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(url)
    page.wait_for_selector("#metrics strong", timeout=10000)
    assert page.title() == "Shigusa"
    assert page.locator("h1").inner_text() == "Shigusa"
    page.wait_for_function("$('stream').textContent.includes('JPEG')")
    assert page.input_value("#format") == "jpeg"
    assert page.input_value("#jpegQuality") == "85"
    assert page.is_visible("#screen") and page.is_hidden("#rawScreen")
    assert page.evaluate("frameId > 0n && timestampUs > 0n && intervalMs > 0")
    # Preserve all 64 bits, skip future extensions, and reject legacy or malformed frames.
    assert page.evaluate("""() => {
        const buf = new ArrayBuffer(48 + 6);
        const h = new DataView(buf);
        h.setUint32(0, 0x41564631);
        h.setUint8(5, 48);
        h.setUint16(8, 2, true);
        h.setUint16(10, 2, true);
        h.setUint32(12, 6, true);
        h.setBigUint64(16, 2n ** 54n + 1n, true);
        h.setBigUint64(24, 2n ** 54n + 3n, true);
        h.setUint8(48, 123);
        const frame = parseFrame(buf);
        if (frame.id !== 2n ** 54n + 1n || frame.time !== 2n ** 54n + 3n ||
            frame.payload[0] !== 123 || frame.payload.length !== 6) return false;
        for (const [index, value] of [[0,0],[4,2],[5,0],[5,16],[5,55],[6,1],[12,5]]) {
            const bad = buf.slice(0);
            new DataView(bad).setUint8(index, value);
            if (parseFrame(bad)) return false;
        }
        return !parseFrame(buf.slice(0, 16));
    }""")
    page.screenshot(path=out / "viewer.png")

    def check_walk():
        gait = page.locator("#gait")
        if not page.is_visible("#legs"):
            return
        step = gait.locator('[data-key="walk"]')
        stop = gait.locator('[data-key="stop"]')
        step.click()
        page.wait_for_function("gait === 'walk'")
        page.wait_for_timeout(420)
        index = page.locator("#character").evaluate("s => s.selectedIndex")
        page.screenshot(path=out / f"walk-{index}.png")
        stop.click()
        page.wait_for_function("gait === 'stop'")
        forward = gait.locator('[data-key="forward"]')
        if forward.is_visible():
            assert page.is_visible("#param-legL")
            page.fill("#speed", "1.8")
            forward.click()
            page.wait_for_function("gait === 'forward'")
            page.wait_for_function("gait === 'stop'", timeout=7000)
            assert page.is_enabled("#param-legL")
            page.click("#home")
        else:
            assert page.is_hidden("#param-legL") and page.is_hidden("#home")

    check_walk()

    # Verify both sources and the cost gate without submitting a paid request.
    page.click("#createCharacter")
    page.fill("#newName", "画面テスト")
    assets = Path(__file__).resolve().parents[2] / "server/assets"
    sample = assets / page.input_value("#character") / "preview.png"
    if not sample.exists():
        sample = sample.parent / "parts/head.png"
    page.set_input_files("#sourceFile", sample)
    page.wait_for_function("document.getElementById('sourcePreview').naturalWidth > 0")
    assert page.is_disabled("#startGeneration")
    page.screenshot(path=out / "upload.png")
    page.click("#fromText")
    page.fill("#newPrompt", "白いシャツの人物")
    assert page.is_hidden("#imagePanel") and page.is_disabled("#startGeneration")
    page.screenshot(path=out / "prompt.png")
    page.click("#creatorClose")

    def capture(name, delay=600):
        page.wait_for_timeout(delay)
        page.locator("canvas:visible").screenshot(path=out / f"{name}.png")

    def press(key):
        page.locator(f'button[data-key="{key}"]').click()

    for x in [0, 1279]:
        page.mouse.move(x, 440)
        capture(f"edge{x}")
    page.mouse.move(0, 440)
    for i in range(3):
        capture(f"sway{i}", [90, 220, 900][i])
    press("manual")
    page.uncheck("#autoBlink")
    assert page.locator('#framing [aria-pressed="true"]').get_attribute("data-key") == "portrait"
    for preset in ["portrait", "face", "full"]:
        press(preset)
        assert page.locator(f'#framing [data-key="{preset}"]').get_attribute("aria-pressed") == "true"
        capture("view-" + preset, 250)
        if preset == "face":
            page.evaluate("""() => {
              const zoom = document.getElementById("param-zoom");
              zoom.value = "1.3";
              zoom.dispatchEvent(new Event("input"));
            }""")
            assert page.evaluate('view.zoom === 1.3 && view.preset === "face"')
    assert page.input_value("#param-zoom") == "1"
    for key in [
        "neutral",
        "smile",
        "surprised",
        "angry",
        "sad",
        "sleepy",
        "wink",
        "neutral",
        "a",
        "o",
    ]:
        press(key)
        capture(key)
    page.click("#reset")
    press("demo")
    for i in range(4):
        capture(f"demo{i}", 460)
    for w in [432, 648, 864, 1296]:
        page.select_option("#size", str(w))
        page.wait_for_function(f"document.querySelector('canvas').width==={w}")
        capture(f"size{w}", 200)
    page.select_option("#size", "432")
    page.fill("#jpegQuality", "70")
    assert page.inner_text("#qualityValue") == "70"
    page.select_option("#format", "i420")
    assert page.is_disabled("#jpegQuality")
    page.uncheck("#simd")
    page.fill("#threads", "3")
    page.press("#threads", "Enter")
    page.select_option("#maxError", "0")
    page.wait_for_function(
        "document.querySelector('#stream').textContent.includes('RAW')"
    )
    page.evaluate("ws.close()")
    page.wait_for_function("!ready")
    page.wait_for_function(
        "ready && displayed>1 && rawCanvas.width===432 && $('stream').textContent.includes('RAW')"
    )
    assert page.is_visible("#rawScreen") and page.is_hidden("#screen")
    capture("raw")
    page.select_option("#format", "jpeg")
    page.wait_for_function("$('stream').textContent.includes('JPEG') && canvas.width===432")
    assert page.is_enabled("#jpegQuality") and page.input_value("#jpegQuality") == "70"
    assert page.is_visible("#screen") and page.is_hidden("#rawScreen")
    capture("jpeg")
    page.evaluate("ws.close()")
    page.wait_for_function("!ready")
    page.wait_for_function(
        "ready && displayed>1 && canvas.width===432 && $('stream').textContent.includes('JPEG')"
    )
    assert page.input_value("#jpegQuality") == "70"
    page.wait_for_timeout(1300)
    print(page.locator("#metrics").inner_text())
    if page.locator("#character option").count() > 1:
        page.select_option("#character", index=1)
        page.wait_for_timeout(500)
        capture("second")
        check_walk()
    page.set_viewport_size({"width": 390, "height": 840})
    page.screenshot(path=out / "mobile.png", full_page=True)
    assert page.evaluate("document.body.scrollWidth<=innerWidth")
    page.click("#createCharacter")
    page.click("#fromImage")
    page.screenshot(path=out / "mobile-creator.png")
    assert page.evaluate("$('creator').scrollWidth <= $('creator').clientWidth")

    # Simulate a reconnect during a retry without starting a generation job.
    job = "generated-" + "0" * 32
    page.route(
        "**/api/generation/" + job,
        lambda route: route.fulfill(
            json={
                "state": "running",
                "stage": "parts",
                "completed": 13,
                "total": 20,
                "active": {"eye_white": 2, "brows": 0},
                "max_attempts": 3,
            }
        ),
    )
    page.evaluate("id => localStorage.setItem('shigusa.lastGeneration', id)", job)
    page.reload()
    page.click("#createCharacter")
    page.wait_for_function("$('jobDetail').textContent.includes('再試行')")
    detail = page.inner_text("#jobDetail")
    assert "13 / 20" in detail and "白目 2/3 回目" in detail
    assert "眉の保存済み候補を再検査中" in detail
    assert page.evaluate("$('creator').scrollWidth <= $('creator').clientWidth")
    assert not errors, errors


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--url", default="http://localhost:8090/")
    p.add_argument("--out", type=Path, default=Path("work/browser"))
    args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(
            executable_path=os.getenv("CHROMIUM"), args=["--enable-unsafe-swiftshader"]
        )
        run(
            browser.new_page(viewport={"width": 1280, "height": 880}),
            args.url,
            args.out,
        )
        browser.close()
