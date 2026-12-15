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
    github = page.get_by_role("link", name="GitHub")
    assert github.is_visible()
    assert github.get_attribute("href") == "https://github.com/w-okada/shigusa"
    assert github.get_attribute("target") == "_blank"
    page.wait_for_function("$('stream').textContent.includes('JPEG')")
    assert page.input_value("#format") == "jpeg"
    assert page.input_value("#jpegQuality") == "85"
    assert page.is_visible("#screen") and page.is_hidden("#rawScreen")
    assert page.evaluate(
        "active.player.frameId > 0n && active.player.timestampUs > 0n && active.player.intervalMs > 0"
    )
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

    # Inspection drives a separate renderer. No trial or paid action is sent.
    selected = page.input_value("#character")
    page.click("#reviewCharacter")
    page.wait_for_selector("#qBody", timeout=30000)
    page.click("#qModes button:nth-child(2)")
    page.click("#qStops button:first-child")
    assert page.locator("#qBefore").bounding_box()["height"] > 145
    assert page.locator("#qAngle").input_value() == "0"
    assert page.input_value("#character") == selected
    page.screenshot(path=out / "quality.png")
    page.click("#qClose")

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
    assert not page.is_checked("#newPainted")
    page.check("#paidConsent")
    page.check("#newPainted")
    assert not page.is_checked("#paidConsent") and page.is_visible("#turnFee")
    page.select_option("#newPreset", "creature")
    assert page.is_disabled("#newPainted") and not page.is_checked("#newPainted")
    page.select_option("#newPreset", "human")
    assert page.is_enabled("#newPainted")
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
    page.click('#yawPresets [data-turn="1"]')
    assert page.evaluate('mode === "manual" && manual.headYaw === 1 && manual.bodyYaw === 1')
    supported = page.evaluate("active.info.hasPaintedViews")
    assert page.is_enabled("#painted") == page.is_checked("#painted") == supported
    if supported:
        assert page.locator("#yawParams output").all_text_contents() == ["45°", "45°"]
        page.uncheck("#painted")
        page.wait_for_function("$('param-headYaw').max === '21'")
    assert page.locator("#yawParams output").all_text_contents() == ["21°", "100%"]
    if supported:
        page.check("#painted")
        page.wait_for_function("$('param-headYaw').max === '45'")
    page.fill("#param-headYaw", "-15")
    assert page.evaluate("manual.headYaw === -15 / Number($('param-headYaw').max) && manual.bodyYaw === 1")
    capture("opposite-turn", 250)
    page.click('#yawPresets [data-turn="0"]')
    assert page.evaluate("manual.headYaw === 0 && manual.bodyYaw === 0")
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
        "$('stream').textContent.includes('RAW')"
    )
    page.evaluate("active.ws.close()")
    page.wait_for_function("!active.ready")
    page.wait_for_function(
        "active.ready && active.player.displayed>1 && active.player.rawCanvas.width===432 && $('stream').textContent.includes('RAW')"
    )
    assert page.is_visible("#rawScreen") and page.is_hidden("#screen")
    capture("raw")
    page.select_option("#format", "jpeg")
    page.wait_for_function("$('stream').textContent.includes('JPEG') && active.player.canvas.width===432")
    assert page.is_enabled("#jpegQuality") and page.input_value("#jpegQuality") == "70"
    assert page.is_visible("#screen") and page.is_hidden("#rawScreen")
    capture("jpeg")
    page.evaluate("active.ws.close()")
    page.wait_for_function("!active.ready")
    page.wait_for_function(
        "active.ready && active.player.displayed>1 && active.player.canvas.width===432 && $('stream').textContent.includes('JPEG')"
    )
    assert page.input_value("#jpegQuality") == "70"
    page.wait_for_timeout(1300)
    print(page.locator("#metrics").inner_text())
    if page.locator("#character option").count() > 1:
        page.select_option("#character", index=1)
        page.wait_for_timeout(500)
        page.wait_for_function("active.ready")
        assert page.is_enabled("#painted") == page.is_checked("#painted") == page.evaluate("active.info.hasPaintedViews")
        capture("second")
        check_walk()
    page.set_viewport_size({"width": 390, "height": 840})
    assert github.is_visible()
    page.screenshot(path=out / "mobile.png", full_page=True)
    assert page.evaluate("document.body.scrollWidth<=innerWidth")
    page.click("#createCharacter")
    page.click("#fromImage")
    page.screenshot(path=out / "mobile-creator.png")
    assert page.evaluate("$('creator').scrollWidth <= $('creator').clientWidth")

    # Simulate a reconnect during a retry without starting a generation job.
    job = "generated-" + "0" * 32
    previews = ["hair_front"]
    page.route(
        "**/api/generation/" + job + "/parts/*",
        lambda route: route.fulfill(path=sample, content_type="image/png"),
    )
    page.route(
        "**/api/generation/" + job,
        lambda route: route.fulfill(
            json={
                "state": "running",
                "stage": "parts",
                "previews": previews,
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
    page.wait_for_function("document.querySelector('#previewList img')?.naturalWidth > 0")
    assert page.locator("#previewList li").all_text_contents() == ["前髪"]
    previews.insert(0, "mouth_open")
    page.wait_for_function("$('previewList').childElementCount === 2")
    assert page.locator("#previewList li").all_text_contents() == ["開いた口", "前髪"]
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
            browser.new_page(locale="ja-JP", viewport={"width": 1280, "height": 880}),
            args.url,
            args.out,
        )
        browser.close()
