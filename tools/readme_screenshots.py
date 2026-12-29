"""Photograph the public build. Interactive chat is opt-in and uses a new browser."""
import argparse
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

SITE = "https://clanker.deucebucket.com"


def capture(page, out, name, region=None):
    page.evaluate("document.fonts.ready")
    assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth")
    target = page.locator(region) if region else page
    target.screenshot(path=out/f"{name}.png", caret="hide")


def converse(page, out, visitor, version):
    page.goto(SITE)
    page.wait_for_selector("#stats b", state="attached")
    expect(page.locator("#mind-version")).to_have_text(version)
    assert not page.locator(".own").count()
    assert not page.is_visible("#owner-review")
    page.locator("#who").fill(visitor)
    turns = 0
    while True:
        text = input("Message on public site (enter to capture, /quit to cancel): ").strip()
        if text == "/quit":
            raise SystemExit("Cancelled")
        if not text:
            if turns >= 2:
                break
            continue
        page.locator("#text").fill(text)
        with page.expect_response(lambda r: r.url == SITE+"/hear" and r.request.method == "POST") as sent:
            page.locator("#send").click()
        response = sent.value
        assert response.ok, response.status
        expect(page.locator("#send")).to_be_enabled(timeout=30000)
        reply = response.json()["reply"]["said"]
        if reply:
            expect(page.locator(".own .words").last).to_have_text(reply["text"])
            print("Clanker:", reply["text"], flush=True)
        else:
            print("Clanker produced no reply.", flush=True)
        turns += 1
    expect(page.locator("#updated")).to_be_hidden()
    page.locator("#text").blur()
    capture(page, out, "chat")
    page.locator("#flow").click()
    expect(page.locator("#f-nodes .module")).to_have_count(12)
    capture(page, out, "flow")
    page.locator("#anatomy").click()
    page.set_viewport_size({"width":390,"height":844})
    page.locator("#log").evaluate("log=>log.scrollTop=log.scrollHeight")
    capture(page, out, "phone")
    (out/"CHAT_VERSION").write_text(version+"\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--visitor", help="Start a real public chat as this visitor. Otherwise read About only.")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    out = args.out
    out.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width":1440,"height":990}, reduced_motion="reduce",
                                locale="en-US", timezone_id="America/Chicago")
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        state = page.request.get(SITE+"/state").json()
        assert state["public"]
        version = state["version"]
        print("Public build", version, flush=True)
        if args.visitor:
            converse(page, out, args.visitor, version)
        page.set_viewport_size({"width":1280,"height":930})
        page.goto(SITE + "/about")
        page.locator("#sizes tr").first.wait_for()
        expect(page.locator("#version")).to_have_text(version)
        page.locator("#live h2:not(:has-text('Shipped changes'))").wait_for()
        page.locator(".hero img").evaluate("img=>img.decode()")
        capture(page, out, "about")
        capture(page, out, "word-trace", "#word-trace")
        assert not errors, errors
        assert page.request.get(SITE+"/state").json()["version"] == version
        (out/"SITE_VERSION").write_text(version+"\n")
        browser.close()


if __name__ == "__main__":
    main()
