"""Exercise the desktop page against an isolated Rust process."""
import base64
import json
import subprocess
from pathlib import Path
from playwright.sync_api import sync_playwright

ui = Path("ui")
html = (ui / "index.html").read_text().replace("/*APP*/", (ui / "app.js").read_text())
html = html.replace("/*STYLE*/", (ui / "style.css").read_text())
for token, file in [("FONT_BODY", "HankenGrotesk-latin"), ("FONT_MONO", "IBMPlexMono-400-latin")]:
    html = html.replace(token, base64.b64encode((ui / "fonts" / (file + ".woff2")).read_bytes()).decode())

out = Path("docs/screenshots")
out.mkdir(exist_ok=True)
with subprocess.Popen(["target/debug/examples/bridge"], stdin=subprocess.PIPE,
                      stdout=subprocess.PIPE, text=True) as db, sync_playwright() as api:
    def rpc(text):
        print(text, file=db.stdin, flush=True)
        return json.loads(db.stdout.readline())

    browser = api.chromium.launch()
    p = browser.new_page(viewport={"width":1180,"height":810})
    p.set_default_timeout(4000)
    errors = []
    p.on("pageerror", lambda error: errors.append(str(error)))
    p.expose_function("rpc", rpc)
    p.evaluate("window.webkit={messageHandlers:{workspace:{postMessage:s=>rpc(s).then(receive)}}}")
    p.set_content(html)
    key = p.keyboard.press
    def go(text):
        for _ in range(60):
            key("Tab")
            if p.evaluate("document.activeElement.tagName==='BUTTON' && document.activeElement.textContent") == text:
                key("Enter")
                p.wait_for_function("!document.body.inert")
                return
        raise AssertionError(text)

    def type_fields(*values):
        for v in values:
            key("Tab")
            p.keyboard.type(v)

    def shot(name):
        p.evaluate("document.fonts.ready")
        assert p.evaluate("document.documentElement.scrollWidth<=innerWidth")
        p.screenshot(path=out / (name + ".png"), full_page=True)

    p.get_by_text("Create workspace").wait_for()
    type_fields("Northstar Studio")
    for _ in range(3):
        key("Tab")
        key("ArrowDown")
    type_fields("09:00", "18:00")
    shot("setup")
    go("Create workspace")
    go("Brands")
    for brand, alias in [("Frame & Field","Studio desk"), ("Northstar Films","Film desk")]:
        p.locator('[name="brand"]').wait_for()
        for _ in range(40):
            key("Tab")
            if p.evaluate("document.activeElement.name==='brand'"):
                break
        p.keyboard.type(brand)
        type_fields("studio@example.org","Pune, India",alias)
        go("Add brand")
    shot("brands")
    go("Select Frame & Field")
    go("Prepare new review")
    shot("layout")
    go("Approve layout")
    p.get_by_text("Approved", exact=True).wait_for()
    go("Overview")
    shot("overview")
    go("Preferences")
    key("Tab")
    key("ArrowDown")
    go("Save preferences")
    p.get_by_text("Review needed", exact=True).wait_for()
    go("Brands")
    go("Select Northstar Films")
    go("Decline")
    p.get_by_text("Declined", exact=True).wait_for()
    go("Starter recipes")
    go("Preview editor")
    p.get_by_text("Live contacts · 0").wait_for()
    shot("recipes")
    assert not errors, errors
    db.stdin.close()
    browser.close()
