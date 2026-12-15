# /// script
# requires-python = ">=3.11"
# dependencies = ["playwright"]
# ///
"""Verify per-pane WebSockets and mouse input against the bundled characters."""

import argparse
import json
import os
from pathlib import Path

from playwright.sync_api import sync_playwright


def run(page, url, out):
    errors, sockets, sent = [], [], []

    def observe(socket):
        messages = []
        sockets.append(socket)
        sent.append(messages)
        socket.on("framesent", lambda data: messages.append(json.loads(data)))

    def latest(index, kind):
        return next((m for m in reversed(sent[index]) if m["type"] == kind), None)

    def wait_for_frames(count):
        page.wait_for_function(
            "n => panes.length === n && panes.every(p => p.ready && p.player.frameId > 2)",
            arg=count,
        )

    def center(index):
        rect = page.locator(".viewport").nth(index).bounding_box()
        return rect["x"] + rect["width"] / 2, rect["y"] + rect["height"] / 2

    page.on("websocket", observe)
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto(url)
    wait_for_frames(1)
    assert page.is_hidden(".removeTile")
    page.select_option("#size", "432")
    page.click('#framing [data-key="face"]')
    for count in range(2, 5):
        page.click("#addTile")
        wait_for_frames(count)
        assert len(sockets) == count
        assert latest(count - 1, "config")["width"] == 432
        assert latest(count - 1, "view")["preset"] == "face"
    supported = page.evaluate("panes.map(p => p.info.hasPaintedViews)")
    assert page.is_enabled("#painted") == page.is_checked("#painted") == supported[3]
    # Inspect the active tile without changing the shared controls or socket count.
    page.click("#reviewCharacter")
    page.wait_for_selector("#qBody")
    assert page.inner_text("#qName") == page.locator("#character option:checked").inner_text()
    page.click("#qClose")
    assert len(sockets) == 4
    assert len(set(page.evaluate("panes.map(p => p.id)"))) == 4
    assert page.locator("#screen").count() == 1
    assert page.is_visible("#ears")
    page.fill("#param-earL", "0.5")
    page.wait_for_function("manual.earL === 0.5")
    assert [bool(latest(i, "param")) for i in range(4)] == page.evaluate(
        "panes.map(p => !!p.info.earPoses)"
    )
    page.click('#framing [data-key="portrait"]')
    page.wait_for_timeout(450)
    assert len({center(i)[0] for i in range(4)}) == 2
    assert len({center(i)[1] for i in range(4)}) == 2
    page.wait_for_function("!!active.player.values")
    page.screenshot(path=out / "four.png")
    assert all(latest(i, "view")["preset"] == "portrait" for i in range(4))

    # The header selection is local. Sidebar settings must survive a switch.
    page.locator(".tileName").nth(1).select_option(index=4)
    page.wait_for_function("active.info?.character === active.select.options[4].value")
    assert page.input_value("#character") == page.locator(".tileName").nth(1).input_value()
    assert len(sockets) == 4
    page.select_option("#character", index=1)
    page.wait_for_function("panes[1].info?.character === active.select.options[1].value")
    assert len(sockets) == 4
    page.click('#expressions [data-key="smile"]')
    assert all(latest(i, "expression")["id"] == "smile" for i in range(4))
    x, y = center(0)
    page.mouse.move(x, y)
    page.mouse.wheel(0, -160)
    page.wait_for_function("panes[0].view.zoom > 1")
    page.mouse.down(button="right")
    page.mouse.move(x + 40, y + 35, steps=5)
    page.mouse.up(button="right")
    page.wait_for_function("panes[0].view.panX > 0 && panes[0].view.panY < 0")
    assert latest(0, "view")["zoom"] > 1
    assert page.is_enabled("#painted") and page.is_checked("#painted")
    # This includes both rigged and frontal-only characters. The selected
    # character on the second tile changed, so read its current capability.
    supported = page.evaluate("panes.map(p => p.info.hasPaintedViews)")
    for i in (1, 2, 3):
        expected = {"type": "view", "preset": "portrait", "painted": supported[i]}
        assert latest(i, "view") == expected
    assert page.evaluate("panes.map(p => p.info.view.painted)") == supported
    assert latest(0, "expression")["id"] == "smile"
    page.mouse.click(x, y)
    page.wait_for_function("!!panes[0].reaction")
    assert latest(0, "expression")["id"] not in ("neutral", "smile")
    assert all(latest(i, "expression")["id"] == "smile" for i in (1, 2, 3))
    page.wait_for_function("!panes[0].reaction", timeout=5000)
    assert latest(0, "expression")["id"] == "smile"
    page.mouse.click(x, y)
    page.click("#reset")
    assert page.evaluate("panes.every(p => !p.reaction)")
    page.click('#framing [data-key="full"]')
    assert page.evaluate("panes.every(p => p.view.preset==='full' && !p.view.panX)")
    page.click('#gait [data-key="walk"]')
    assert all(latest(i, "walk")["action"] == "walk" for i in range(4))
    page.click('#gait [data-key="stop"]')
    page.select_option("#format", "i420")
    page.wait_for_function("panes.every(p => !p.player.rawCanvas.hidden)")
    page.screenshot(path=out / "raw.png")

    # Closing one connection leaves all others streaming. Deletion must
    # cancel reconnect and release the correct socket, including the first.
    page.evaluate("panes[1].ws.close()")
    page.wait_for_function("!panes[1].ready")
    prev = page.evaluate("Number(panes[0].player.frameId)")
    wait_for_frames(4)
    page.wait_for_function("panes.every(p => !p.player.rawCanvas.hidden)")
    assert len(sockets) == 5 and sockets[1].is_closed()
    assert page.evaluate("Number(panes[0].player.frameId)") > prev
    page.select_option("#format", "jpeg")
    page.wait_for_function("panes.every(p => !p.player.canvas.hidden)")
    page.set_viewport_size({"width": 390, "height": 844})
    page.screenshot(path=out / "mobile.png", full_page=True)
    assert page.evaluate("document.body.scrollWidth <= innerWidth")
    for n in [3, 2, 1]:
        page.locator(".removeTile").first.click()
        wait_for_frames(n)
    page.wait_for_timeout(1200)
    assert len(sockets) == 5 and sum(not s.is_closed() for s in sockets) == 1
    assert page.is_hidden(".removeTile")
    assert page.is_visible("#ears") == page.evaluate("!!active.info.earPoses")
    assert page.locator("#screen").count() == 1
    page.mouse.click(*center(0))
    page.wait_for_function("!!active.reaction")
    assert latest(3, "expression")["id"] != "neutral"
    page.wait_for_function("!active.reaction", timeout=5000)
    assert latest(3, "expression")["id"] == "neutral"
    assert not errors, errors


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="http://127.0.0.1:8090/")
    parser.add_argument("--out", type=Path, default=Path("work/tiles"))
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(
            executable_path=os.getenv("CHROMIUM"), args=["--enable-unsafe-swiftshader"]
        )
        page = browser.new_page(viewport={"width": 1440, "height": 900})
        page.set_default_timeout(8000)
        run(page, args.url, args.out)
        browser.close()
        print("Tile layout, WebSocket sessions, shared controls and mouse input OK")
