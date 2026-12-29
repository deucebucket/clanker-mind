"""Capture actual release screens on a clean loopback server. No visitor state."""
from pathlib import Path
import tempfile
from playwright.sync_api import sync_playwright, expect
from check_thoughts import launch

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT/"docs"


def capture(page, name, region=None):
    page.evaluate("document.fonts.ready")
    assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth")
    target = page.locator(region) if region else page
    target.screenshot(path=OUT/f"{name}.png", animations="disabled", caret="hide")


def main():
    with tempfile.TemporaryDirectory() as tmp, launch(Path(tmp)/"blank.words") as url, sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 1440, "height": 930},
                                reduced_motion="reduce", locale="en-US", timezone_id="America/Chicago")
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.goto(url)
        page.wait_for_selector("#stats b", state="attached")
        page.evaluate("""async () => {const image=new Image();image.src=document.querySelector('#brain image').href.baseVal;await image.decode()}""")
        page.locator("#who").fill("Demo")
        for text in ["My name is Orion.", "What is my name?"]:
            page.locator("#text").fill(text)
            page.locator("#send").click()
            expect(page.locator("#send")).to_be_enabled()
        expect(page.locator(".own .words").last).to_contain_text("Orion")
        page.locator("#text").blur()
        capture(page, "chat")
        page.locator("#flow").click()
        expect(page.locator("#f-nodes .module")).to_have_count(12)
        capture(page, "flow")
        page.locator("#anatomy").click()
        page.set_viewport_size({"width":390,"height":844})
        page.locator(".own .words").last.scroll_into_view_if_needed()
        expect(page.locator(".own .words").last).to_be_in_viewport()
        capture(page, "phone")
        page.set_viewport_size({"width":1280,"height":930})
        page.goto(url + "/about")
        page.locator("#sizes tr").first.wait_for()
        page.locator("#live h2:not(:has-text('Shipped changes'))").wait_for()
        page.locator(".hero img").evaluate("img=>img.decode()")
        capture(page, "about")
        capture(page, "word-trace", "#word-trace")
        assert not errors, errors
        browser.close()


if __name__ == "__main__":
    main()
