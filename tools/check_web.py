"""Exercise a real word web on disposable weights, including changing context."""
from pathlib import Path
import sys
import tempfile
import shutil
from playwright.sync_api import sync_playwright, expect
from check_thoughts import launch


def main():
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        weights = Path(tmp)/"scratch.words"
        shutil.copyfile(sys.argv[1], weights)
        with launch(weights) as url:
            browser = pw.chromium.launch()
            for w,h in [(1280,800),(390,844)]:
                page = browser.new_page(viewport={"width":w,"height":h})
                page.set_default_timeout(12000)
                errors = []
                page.on("pageerror", lambda e: errors.append(str(e)))
                page.goto(url)
                page.locator("#who").fill("Demo"+str(w))
                for i,line in enumerate(["We beat that topic to death.", "I am grieving the death of my mother."]):
                    page.locator("#text").fill(line)
                    page.locator("#send").click()
                    expect(page.locator("#send")).to_be_enabled(timeout=20000)
                    assert not page.locator("#oops").inner_text(), page.locator("#oops").inner_text()
                    expect(page.locator(".backdrop")).to_have_count(i+1)
                    expect(page.locator(".backdrop summary").last).to_contain_text(str(i)+" earlier")
                    page.locator("#links").click()
                    page.select_option("#web-focus","death")
                    previous=page.locator('[data-web-layer="previous"]')
                    assert previous.is_disabled() == (i == 0)
                page.locator("#web-expand").click()
                positions = []
                weights_seen = []
                for mode in ["base","context","previous"]:
                    page.locator(f'[data-web-layer="{mode}"]').click()
                    circles=page.locator("#network circle")
                    assert circles.count() >= 7
                    assert circles.evaluate_all("""els=>els.every((e,i)=>els.slice(i+1).every(f=>Math.hypot(e.cx.baseVal.value-f.cx.baseVal.value,e.cy.baseVal.value-f.cy.baseVal.value)>=e.r.baseVal.value+f.r.baseVal.value))""")
                    positions.append(circles.evaluate_all("els=>els.map(e=>[e.cx.baseVal.value,e.cy.baseVal.value])"))
                    weights_seen.append(circles.evaluate_all("els=>els.map(e=>e.r.baseVal.value)"))
                    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
                assert positions[0] == positions[1] == positions[2]
                assert weights_seen[0] != weights_seen[1] != weights_seen[2]
                page.locator('[data-web-layer="context"]').click()
                if len(sys.argv)>2:
                    page.screenshot(path=sys.argv[2]+str(w)+".png")
                node=page.locator('#network g[aria-label^="death,"]')
                node.press("Enter")
                expect(page.locator("#web-evidence-rows")).to_contain_text("Affect fit")
                expect(page.locator("#web-evidence-rows")).to_contain_text("previous")
                page.keyboard.press("Escape")
                expect(page.locator("#web-expand")).to_have_attribute("aria-pressed","false")
                assert not errors,errors
                page.close()
                print("Three web layers, changing sizes, fixed positions, keyboard evidence and return", w)
            browser.close()


if __name__ == "__main__":
    main()
